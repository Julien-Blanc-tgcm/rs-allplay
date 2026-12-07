// SPDX-License-Identifier: BSL-1.0
//! Écoute des ports annexes d'un lecteur AllPlay réel.
//!
//! Les lecteurs observés exposent, en plus d'AllJoyn sur le port `9955`,
//! plusieurs services : `2870` (description UPnP/DLNA du renderer), `8080` et
//! `8086` (serveurs HTTP) et `8087` (protocole binaire muet à la connexion).
//! L'hypothèse à vérifier est que la composition des zones, ou la mise en
//! route du flux entre meneur et esclaves, emprunte l'un de ces canaux plutôt
//! que le bus AllJoyn.
//!
//! Ce module ouvre les mêmes ports en TCP et en UDP, puis journalise chaque
//! connexion et chaque charge utile reçue. Il ne répond rien : son but est
//! d'observer ce qu'un meneur envoie à un lecteur qu'il croit membre de sa
//! zone, pas de simuler un service complet.

use std::net::SocketAddr;

use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, TcpStream, UdpSocket};

use crate::trace::Tracer;

/// Ports annexes écoutés par défaut, relevés sur un lecteur AllPlay réel.
///
/// Le port `80` (interface web LuCI) et le port `9955` (routeur AllJoyn, déjà
/// utilisé par le routeur local) sont volontairement exclus.
pub const DEFAULT_PORTS: &[u16] = &[2870, 8080, 8086, 8087];

/// Longueur maximale d'une charge utile affichée dans une trace.
const MAX_DUMP: usize = 256;

/// Analyse une liste de ports séparés par des virgules.
///
/// La valeur vide ou `none` désactive l'écoute.
pub fn parse_ports(value: &str) -> Result<Vec<u16>, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
        return Ok(Vec::new());
    }
    let mut ports = Vec::new();
    for part in trimmed.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let port: u16 = part
            .parse()
            .map_err(|_| format!("port d'écoute invalide : {part}"))?;
        if port == 0 {
            return Err("le port d'écoute 0 n'est pas valide".to_owned());
        }
        if !ports.contains(&port) {
            ports.push(port);
        }
    }
    Ok(ports)
}

/// Ouvre un écouteur TCP et un socket UDP sur chaque port, sans bloquer.
///
/// Chaque écouteur tourne dans sa propre tâche. Un port déjà occupé est
/// signalé puis ignoré, pour ne pas empêcher le serveur de démarrer.
pub fn start(ports: &[u16], tracer: &Tracer) {
    for &port in ports {
        let tcp_tracer = tracer.clone();
        tokio::spawn(async move {
            listen_tcp(port, tcp_tracer).await;
        });

        let udp_tracer = tracer.clone();
        tokio::spawn(async move {
            listen_udp(port, udp_tracer).await;
        });
    }
}

/// Boucle d'acceptation TCP d'un port annexe.
async fn listen_tcp(port: u16, tracer: Tracer) {
    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(listener) => listener,
        Err(error) => {
            tracer.info(&format!("[capture tcp {port}] écoute impossible : {error}"));
            return;
        }
    };
    tracer.info(&format!("[capture tcp {port}] écoute ouverte"));
    loop {
        match listener.accept().await {
            Ok((stream, peer)) => {
                let tracer = tracer.clone();
                tokio::spawn(async move {
                    handle_tcp(stream, peer, port, tracer).await;
                });
            }
            Err(error) => {
                tracer.info(&format!(
                    "[capture tcp {port}] acceptation impossible : {error}"
                ));
            }
        }
    }
}

/// Lit et journalise les octets d'une connexion TCP jusqu'à sa fermeture.
async fn handle_tcp(mut stream: TcpStream, peer: SocketAddr, port: u16, tracer: Tracer) {
    tracer.info(&format!("[capture tcp {port}] connexion de {peer}"));
    let mut buffer = vec![0u8; 4096];
    loop {
        match stream.read(&mut buffer).await {
            Ok(0) => {
                tracer.info(&format!("[capture tcp {port}] {peer} a fermé la connexion"));
                return;
            }
            Ok(read) => {
                let payload = &buffer[..read];
                tracer.info(&format!(
                    "[capture tcp {port}] {peer} -> nous : {read} octets {}",
                    describe(payload)
                ));
            }
            Err(error) => {
                tracer.info(&format!(
                    "[capture tcp {port}] lecture de {peer} impossible : {error}"
                ));
                return;
            }
        }
    }
}

/// Boucle de réception UDP d'un port annexe.
async fn listen_udp(port: u16, tracer: Tracer) {
    let socket = match UdpSocket::bind(("0.0.0.0", port)).await {
        Ok(socket) => socket,
        Err(error) => {
            tracer.info(&format!("[capture udp {port}] écoute impossible : {error}"));
            return;
        }
    };
    tracer.info(&format!("[capture udp {port}] écoute ouverte"));
    let mut buffer = vec![0u8; 65535];
    loop {
        match socket.recv_from(&mut buffer).await {
            Ok((read, peer)) => {
                let payload = &buffer[..read];
                tracer.info(&format!(
                    "[capture udp {port}] {peer} -> nous : {read} octets {}",
                    describe(payload)
                ));
            }
            Err(error) => {
                tracer.info(&format!(
                    "[capture udp {port}] réception impossible : {error}"
                ));
            }
        }
    }
}

/// Résume une charge utile en hexadécimal et en texte imprimable.
///
/// Les charges utiles binaires restent lisibles en hexadécimal ; les charges
/// textuelles (HTTP, XML, JSON) apparaissent en clair. Au-delà de
/// [`MAX_DUMP`] octets, le résumé est tronqué.
pub fn describe(payload: &[u8]) -> String {
    let shown = &payload[..payload.len().min(MAX_DUMP)];
    let mut hex = String::with_capacity(shown.len() * 2);
    let mut text = String::with_capacity(shown.len());
    for byte in shown {
        hex.push_str(&format!("{byte:02x}"));
        let character = char::from(*byte);
        text.push(if character.is_ascii_graphic() || character == ' ' {
            character
        } else {
            '.'
        });
    }
    let ellipsis = if payload.len() > MAX_DUMP { "…" } else { "" };
    format!("hex={hex}{ellipsis} texte=\"{text}{ellipsis}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ports_can_be_disabled() {
        assert_eq!(parse_ports("none").unwrap(), Vec::<u16>::new());
        assert_eq!(parse_ports(" ").unwrap(), Vec::<u16>::new());
    }

    #[test]
    fn ports_are_deduplicated_and_trimmed() {
        assert_eq!(
            parse_ports(" 2870, 8080 ,8086,8087,8080 ").unwrap(),
            vec![2870, 8080, 8086, 8087]
        );
    }

    #[test]
    fn invalid_ports_are_rejected() {
        assert!(parse_ports("2870,abc").is_err());
        assert!(parse_ports("0").is_err());
        assert!(parse_ports("70000").is_err());
    }

    #[test]
    fn text_and_binary_payloads_are_readable() {
        let described = describe(b"GET / HTTP/1.1\r\n");
        assert!(described.contains("hex=474554"), "{described}");
        assert!(
            described.contains("texte=\"GET / HTTP/1.1..\""),
            "{described}"
        );

        let described = describe(&[0x00, 0xff, 0x41]);
        assert!(described.contains("hex=00ff41"), "{described}");
        assert!(described.contains("texte=\"..A\""), "{described}");
    }

    #[test]
    fn long_payloads_are_truncated() {
        let payload = vec![b'A'; MAX_DUMP + 10];
        let described = describe(&payload);
        assert!(described.contains('…'), "{described}");
    }
}
