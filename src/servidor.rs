#[allow(dead_code)]
mod cupos;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Estado { capacidad: u32, ocupados: u32 }

fn responder(stream: &mut TcpStream, codigo: &str, tipo: &str, cuerpo: &str) {
    let cabecera = format!("HTTP/1.1 {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n", codigo, tipo, cuerpo.len());
    let _ = stream.write_all(cabecera.as_bytes());
    let _ = stream.write_all(cuerpo.as_bytes());
}

fn atender(mut stream: TcpStream, compartido: Arc<Mutex<Estado>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
    let mut datos = Vec::new();
    let mut bloque = [0u8; 1024];
    while !datos.windows(4).any(|v| v == b"\r\n\r\n") {
        match stream.read(&mut bloque) {
            Ok(0) | Err(_) => return,
            Ok(n) => datos.extend_from_slice(&bloque[..n]),
        }
        if datos.len() > 8192 {
            responder(&mut stream, "431 Request Header Fields Too Large", "text/plain", "Solicitud demasiado grande");
            return;
        }
    }
    let texto = match std::str::from_utf8(&datos) { Ok(t) => t, Err(_) => {
        responder(&mut stream, "400 Bad Request", "text/plain", "Solicitud invalida"); return;
    }};
    let partes: Vec<&str> = texto.lines().next().unwrap_or("").split_whitespace().collect();
    if partes.len() != 3 { responder(&mut stream, "400 Bad Request", "text/plain", "Solicitud invalida"); return; }
    let (metodo, destino) = (partes[0], partes[1]);
    if metodo == "GET" && destino == "/" {
        responder(&mut stream, "200 OK", "text/html", include_str!("../web/index.html")); return;
    }
    if metodo == "GET" && destino == "/api/estado" {
        let estado = match compartido.lock() { Ok(e) => e, Err(_) => {
            responder(&mut stream, "500 Internal Server Error", "text/plain", "Estado no disponible"); return;
        }};
        let cuerpo = format!("{{\"capacidad\":{},\"ocupados\":{},\"disponibles\":{}}}", estado.capacidad, estado.ocupados, estado.capacidad - estado.ocupados);
        responder(&mut stream, "200 OK", "application/json", &cuerpo); return;
    }
    let (ruta, consulta) = destino.split_once('?').unwrap_or((destino, ""));
    if metodo != "POST" || (ruta != "/api/reservar" && ruta != "/api/cancelar") {
        responder(&mut stream, "404 Not Found", "text/plain", "Ruta no encontrada"); return;
    }
    // Solo se admiten enteros decimales en el rango de u32. Cero llega al núcleo y es rechazado allí.
    let cantidad = consulta.strip_prefix("cantidad=").filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())).and_then(|v| v.parse::<u32>().ok());
    let cantidad = match cantidad { Some(n) => n, None => {
        responder(&mut stream, "400 Bad Request", "application/json", "{\"error\":\"Ingrese un entero entre 0 y 4294967295\"}"); return;
    }};
    // El bloqueo abarca lectura, decisión y escritura: evita consumir dos veces el mismo cupo.
    let mut estado = match compartido.lock() { Ok(e) => e, Err(_) => {
        responder(&mut stream, "500 Internal Server Error", "text/plain", "Estado no disponible"); return;
    }};
    let antes = estado.ocupados;
    let (aceptada, despues) = if ruta == "/api/reservar" {
        cupos::reservar(estado.capacidad, antes, cantidad)
    } else {
        cupos::cancelar(estado.capacidad, antes, cantidad)
    };
    estado.ocupados = despues;
    let cuerpo = format!("{{\"aceptada\":{},\"antes\":{},\"ocupados\":{},\"capacidad\":{},\"disponibles\":{},\"cantidad\":{}}}", aceptada, antes, despues, estado.capacidad, estado.capacidad - despues, cantidad);
    responder(&mut stream, "200 OK", "application/json", &cuerpo);
}

fn main() {
    let direccion = std::env::var("CUPOS_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let listener = TcpListener::bind(&direccion).expect("No se pudo abrir el puerto. Cierre la otra instancia o cambie CUPOS_ADDR.");
    let estado = Arc::new(Mutex::new(Estado { capacidad: 30, ocupados: 28 }));
    println!("Cupos PDD: http://{}", direccion);
    println!("Estado inicial: 30 cupos, 28 ocupados. Ctrl+C para detener.");
    for stream in listener.incoming().flatten() {
        let estado = Arc::clone(&estado);
        std::thread::spawn(move || atender(stream, estado));
    }
}
