use std::net::{TcpListener, TcpStream};
use std::io::Read;
use sha1::{Sha1, Digest}; // Pour le hachage
use base64::prelude::*;   // Pour l'encodage (la version 0.22 demande le prelude)
use base64::Engine;
use std::io::Write;
use std::thread;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;

    let mut buffer = [0; 1024];

    // accept connections and process them serially
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {

                thread::spawn(move || {
                    // --- TOUT TON CODE DE CLIENT VA ICI ---
                    
                    // 1. Handshake
                    // (Ton code de handshake...)
                    let size = stream.read(&mut buffer).unwrap();
                    let request = String::from_utf8_lossy(&buffer[0..size]);
                    for line in request.lines(){
                        if line.starts_with("Sec-WebSocket-Key:"){
                            match line.split_once(':') {
                                Some((_, value)) => {
                                    // Le underscore (_) veut dire "je m'en fiche de la partie gauche"
                                    // 'value' est la partie droite brute (ex: "  dGhl...")
                                    let mut clean_key = value.trim();
                                    let mut key_concat = String::from(clean_key);
                                    // C'est ici que tu devras calculer la réponse plus tard...
                                    key_concat.push_str("258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
                        
                                    let mut hasher = Sha1::new();

                                    // 2. Lui donner ta string (convertie en octets)
                                    hasher.update(key_concat.as_bytes());

                                    // 3. Récupérer le hash
                                    let result = hasher.finalize();


                                    let accept_key = BASE64_STANDARD.encode(result);

                                    println!("Clé prête à envoyer : {}", accept_key);

                                    let response = format!(
                                        "HTTP/1.1 101 Switching Protocols\r\n\
                                        Upgrade: websocket\r\n\
                                        Connection: Upgrade\r\n\
                                        Sec-WebSocket-Accept: {}\r\n\
                                        \r\n",
                                        accept_key // On insère ta clé ici
                                    );

                                    // Envoi dans le tuyau
                                    stream.write_all(response.as_bytes()).unwrap();
                                    // 2. La boucle infinie de discussion
                                    loop {
                                        // (Ton futur code de lecture de bits...)
                                        // Si le client quitte, on break, le thread meurt, c'est propre.
                                    }
                    
                                } // Fin du thread
                                None => println!("Bizarre, pas de deux-points ?"),
                            }
                            
                        }
                    }
                });
                //println!("{}", request);
            },
            Err(e) => {
                println!("Erreur de connexion : {}", e);
            }
        }
    }
    Ok(())
}