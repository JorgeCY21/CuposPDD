#[allow(dead_code)]
mod cupos;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone)]
struct Taller {
    id: u32,
    titulo: String,
    categoria: String,
    fecha: String,
    hora: String,
    sala: String,
    capacidad: u32,
    ocupados: u32,
}
#[derive(Clone)]
struct Reserva {
    id: u32,
    taller: u32,
    nombre: String,
    cantidad: u32,
    activa: bool,
    creada: u64,
}
#[derive(Clone)]
struct Evento {
    fecha: u64,
    descripcion: String,
    aceptada: bool,
}
#[derive(Clone)]
struct Estado {
    talleres: Vec<Taller>,
    reservas: Vec<Reserva>,
    eventos: Vec<Evento>,
    siguiente: u32,
}

fn ahora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn json(s: &str) -> String {
    let mut r = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            '\n' => r.push_str("\\n"),
            '\r' => r.push_str("\\r"),
            '\t' => r.push_str("\\t"),
            c if c < ' ' => r.push_str(&format!("\\u{:04x}", c as u32)),
            c => r.push(c),
        }
    }
    r.push('"');
    r
}
fn codificar(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("{:02x}", b)).collect()
}
fn decodificar(s: &str) -> Result<String, String> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return Err("Texto de almacenamiento invalido".into());
    }
    let b: Result<Vec<u8>, _> = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
        .collect();
    String::from_utf8(b.map_err(|_| "Texto hexadecimal invalido")?)
        .map_err(|_| "UTF-8 invalido".into())
}
fn entero(s: &str) -> Result<u32, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Se requiere un entero no negativo".into());
    }
    s.parse().map_err(|_| "Entero fuera de rango".into())
}
fn campo<'a>(p: &'a HashMap<String, String>, k: &str) -> Result<&'a str, String> {
    p.get(k)
        .map(|s| s.as_str())
        .ok_or_else(|| format!("Falta el campo {}", k))
}
fn parametros(s: &str) -> Result<HashMap<String, String>, String> {
    fn url(s: &str) -> Result<String, String> {
        let mut r = Vec::new();
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                b'+' => r.push(b' '),
                b'%' => {
                    if i + 2 >= b.len() {
                        return Err("URL invalida".into());
                    }
                    let h = std::str::from_utf8(&b[i + 1..i + 3]).map_err(|_| "URL invalida")?;
                    r.push(u8::from_str_radix(h, 16).map_err(|_| "URL invalida")?);
                    i += 2;
                }
                x => r.push(x),
            }
            i += 1;
        }
        String::from_utf8(r).map_err(|_| "UTF-8 invalido".into())
    }
    let mut r = HashMap::new();
    for pair in s.split('&').filter(|s| !s.is_empty()) {
        let (k, v) = pair.split_once('=').ok_or("Parametro invalido")?;
        if r.insert(url(k)?, url(v)?).is_some() {
            return Err("Parametros duplicados".into());
        }
    }
    Ok(r)
}
impl Estado {
    fn inicial() -> Self {
        let talleres = vec![
            Taller {
                id: 1,
                titulo: "Introducción a la robótica".into(),
                categoria: "Tecnología".into(),
                fecha: "2026-12-07".into(),
                hora: "15:00".into(),
                sala: "Laboratorio de innovación".into(),
                capacidad: 30,
                ocupados: 28,
            },
            Taller {
                id: 2,
                titulo: "Diseña tu primera interfaz".into(),
                categoria: "Diseño".into(),
                fecha: "2026-12-08".into(),
                hora: "10:00".into(),
                sala: "Aula creativa · B201".into(),
                capacidad: 24,
                ocupados: 10,
            },
            Taller {
                id: 3,
                titulo: "Ideas que se convierten en proyectos".into(),
                categoria: "Emprendimiento".into(),
                fecha: "2026-12-09".into(),
                hora: "16:00".into(),
                sala: "Sala de emprendimiento".into(),
                capacidad: 20,
                ocupados: 20,
            },
        ];
        let names = [
            "Lucía Torres",
            "Diego Mendoza",
            "Valeria Rojas",
            "Mateo Flores",
            "Camila Vargas",
            "Adrián Quispe",
            "Sofía Ramos",
            "Daniel Castro",
            "Mariana Vega",
            "Gabriel Salas",
            "Paula Medina",
            "Sebastián León",
            "Isabella Cruz",
        ];
        let mut reservas = Vec::new();
        let mut n = 0;
        for (taller, count, cantidad) in [(1, 7, 4), (2, 2, 5), (3, 4, 5)] {
            for _ in 0..count {
                reservas.push(Reserva {
                    id: n + 1,
                    taller,
                    nombre: names[n as usize].into(),
                    cantidad,
                    activa: true,
                    creada: ahora(),
                });
                n += 1;
            }
        }
        Self {
            talleres,
            reservas,
            eventos: vec![],
            siguiente: n + 1,
        }
    }
    fn datos(&self) -> String {
        let ts:Vec<String>=self.talleres.iter().map(|t|format!("{{\"id\":{},\"titulo\":{},\"categoria\":{},\"fecha\":{},\"hora\":{},\"sala\":{},\"capacidad\":{},\"ocupados\":{},\"disponibles\":{}}}",t.id,json(&t.titulo),json(&t.categoria),json(&t.fecha),json(&t.hora),json(&t.sala),t.capacidad,t.ocupados,t.capacidad-t.ocupados)).collect();
        let rs:Vec<String>=self.reservas.iter().rev().map(|r|format!("{{\"id\":{},\"taller\":{},\"nombre\":{},\"cantidad\":{},\"activa\":{},\"creada\":{}}}",r.id,r.taller,json(&r.nombre),r.cantidad,r.activa,r.creada)).collect();
        let es: Vec<String> = self
            .eventos
            .iter()
            .rev()
            .take(40)
            .map(|e| {
                format!(
                    "{{\"fecha\":{},\"descripcion\":{},\"aceptada\":{}}}",
                    e.fecha,
                    json(&e.descripcion),
                    e.aceptada
                )
            })
            .collect();
        format!(
            "{{\"talleres\":[{}],\"reservas\":[{}],\"eventos\":[{}]}}",
            ts.join(","),
            rs.join(","),
            es.join(",")
        )
    }
    fn validar(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        let mut talleres = HashSet::new();
        for t in &self.talleres {
            if !talleres.insert(t.id) || t.capacidad == 0 || t.ocupados > t.capacidad {
                return Err("Taller incoherente".into());
            }
            let suma: u64 = self
                .reservas
                .iter()
                .filter(|r| r.taller == t.id && r.activa)
                .map(|r| r.cantidad as u64)
                .sum();
            if suma != t.ocupados as u64 {
                return Err("Las reservas no coinciden con la ocupacion".into());
            }
        }
        for r in &self.reservas {
            if !ids.insert(r.id)
                || !talleres.contains(&r.taller)
                || r.cantidad == 0
                || r.cantidad > 5
                || r.nombre.is_empty()
            {
                return Err("Reserva incoherente".into());
            }
        }
        Ok(())
    }
    fn guardar(&self, path: &Path) -> Result<(), String> {
        self.validar()?;
        let mut lines = vec!["CUPOS-PDD-V2".to_string()];
        for t in &self.talleres {
            lines.push(format!(
                "T\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                t.id,
                t.capacidad,
                t.ocupados,
                codificar(&t.titulo),
                codificar(&t.categoria),
                codificar(&t.fecha),
                codificar(&t.hora),
                codificar(&t.sala)
            ));
        }
        for r in &self.reservas {
            lines.push(format!(
                "R\t{}\t{}\t{}\t{}\t{}\t{}",
                r.id,
                r.taller,
                r.cantidad,
                r.activa as u8,
                r.creada,
                codificar(&r.nombre)
            ));
        }
        for e in &self.eventos {
            lines.push(format!(
                "E\t{}\t{}\t{}",
                e.fecha,
                e.aceptada as u8,
                codificar(&e.descripcion)
            ));
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temporal = path.with_extension("tmp");
        std::fs::write(&temporal, lines.join("\n")).map_err(|e| e.to_string())?;
        std::fs::rename(&temporal, path).map_err(|e| e.to_string())
    }
    fn cargar(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            let s = Self::inicial();
            s.guardar(path)?;
            return Ok(s);
        }
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut lines = text.lines();
        if lines.next() != Some("CUPOS-PDD-V2") {
            return Err("Formato desconocido".into());
        }
        let mut s = Self {
            talleres: vec![],
            reservas: vec![],
            eventos: vec![],
            siguiente: 1,
        };
        for line in lines {
            let p: Vec<&str> = line.split('\t').collect();
            match p.first().copied() {
                Some("T") if p.len() == 9 => s.talleres.push(Taller {
                    id: entero(p[1])?,
                    capacidad: entero(p[2])?,
                    ocupados: entero(p[3])?,
                    titulo: decodificar(p[4])?,
                    categoria: decodificar(p[5])?,
                    fecha: decodificar(p[6])?,
                    hora: decodificar(p[7])?,
                    sala: decodificar(p[8])?,
                }),
                Some("R") if p.len() == 7 && (p[4] == "0" || p[4] == "1") => {
                    s.reservas.push(Reserva {
                        id: entero(p[1])?,
                        taller: entero(p[2])?,
                        cantidad: entero(p[3])?,
                        activa: p[4] == "1",
                        creada: p[5].parse().map_err(|_| "Fecha invalida")?,
                        nombre: decodificar(p[6])?,
                    })
                }
                Some("E") if p.len() == 4 && (p[2] == "0" || p[2] == "1") => {
                    s.eventos.push(Evento {
                        fecha: p[1].parse().map_err(|_| "Fecha invalida")?,
                        aceptada: p[2] == "1",
                        descripcion: decodificar(p[3])?,
                    })
                }
                _ => return Err("Registro de almacenamiento invalido".into()),
            }
        }
        if s.talleres.is_empty() {
            return Err("No se encontraron talleres".into());
        }
        s.validar()?;
        s.siguiente = s
            .reservas
            .iter()
            .map(|r| r.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("Identificadores agotados")?;
        Ok(s)
    }
    fn aplicar(
        &mut self,
        ruta: &str,
        p: &HashMap<String, String>,
    ) -> Result<(bool, String), String> {
        if ruta == "/api/reservas" {
            let tid = entero(campo(p, "taller")?)?;
            let cantidad = entero(campo(p, "cantidad")?)?;
            let nombre = campo(p, "nombre")?.trim();
            if nombre.chars().count() < 3
                || nombre.chars().count() > 70
                || !nombre
                    .chars()
                    .all(|c| c.is_alphanumeric() || " '-.".contains(c))
            {
                return Err("El nombre debe tener entre 3 y 70 caracteres: letras, numeros, espacios, punto, guion o apostrofo".into());
            }
            let t = self
                .talleres
                .iter_mut()
                .find(|t| t.id == tid)
                .ok_or("Taller no encontrado")?;
            let (aceptada, nuevos) = cupos::reservar_grupo(t.capacidad, t.ocupados, cantidad);
            t.ocupados = nuevos;
            let mensaje = if aceptada {
                let id = self.siguiente;
                self.siguiente = id.checked_add(1).ok_or("Identificadores agotados")?;
                self.reservas.push(Reserva {
                    id,
                    taller: tid,
                    nombre: nombre.into(),
                    cantidad,
                    activa: true,
                    creada: ahora(),
                });
                format!(
                    "Reserva CP-{:04} confirmada para {}: {} cupo(s).",
                    id, nombre, cantidad
                )
            } else if cantidad == 0 || cantidad > 5 {
                "Cada reserva debe incluir entre 1 y 5 cupos.".into()
            } else {
                format!(
                    "Quedan {} cupos disponibles. No se modifico la ocupacion.",
                    t.capacidad - t.ocupados
                )
            };
            self.eventos.push(Evento {
                fecha: ahora(),
                descripcion: mensaje.clone(),
                aceptada,
            });
            Ok((aceptada, mensaje))
        } else if ruta == "/api/cancelar" {
            let id = entero(campo(p, "id")?)?;
            let r = self
                .reservas
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or("Reserva no encontrada")?;
            let t = self
                .talleres
                .iter_mut()
                .find(|t| t.id == r.taller)
                .ok_or("Taller no encontrado")?;
            let (aceptada, nuevos, activa) =
                cupos::cancelar_registro(t.capacidad, t.ocupados, r.cantidad, r.activa);
            t.ocupados = nuevos;
            r.activa = activa;
            let mensaje = if aceptada {
                format!(
                    "Reserva CP-{:04} cancelada. Se liberaron {} cupo(s).",
                    id, r.cantidad
                )
            } else {
                format!(
                    "La reserva CP-{:04} ya estaba cancelada. No se liberaron mas cupos.",
                    id
                )
            };
            self.eventos.push(Evento {
                fecha: ahora(),
                descripcion: mensaje.clone(),
                aceptada,
            });
            Ok((aceptada, mensaje))
        } else {
            Err("Operacion desconocida".into())
        }
    }
    fn csv(&self) -> String {
        fn cell(s: &str) -> String {
            let prefix = if s.starts_with(['=', '+', '-', '@']) {
                "'"
            } else {
                ""
            };
            format!("\"{}{}\"", prefix, s.replace('"', "\"\""))
        }
        let mut rows = vec!["\u{feff}Codigo,Responsable,Taller,Cupos,Estado".to_string()];
        for r in &self.reservas {
            let t = self.talleres.iter().find(|t| t.id == r.taller).unwrap();
            rows.push(format!(
                "CP-{:04},{},{},{},{}",
                r.id,
                cell(&r.nombre),
                cell(&t.titulo),
                r.cantidad,
                if r.activa { "Activa" } else { "Cancelada" }
            ));
        }
        rows.join("\r\n")
    }
}
fn responder(s: &mut TcpStream, codigo: &str, tipo: &str, cuerpo: &str) {
    let descarga = if tipo == "text/csv" {
        "Content-Disposition: attachment; filename=reservas-cupos.csv\r\n"
    } else {
        ""
    };
    let h=format!("HTTP/1.1 {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\n{}Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",codigo,tipo,cuerpo.len(),descarga);
    let _ = s.write_all(h.as_bytes());
    let _ = s.write_all(cuerpo.as_bytes());
}
fn atender(mut stream: TcpStream, compartido: Arc<Mutex<Estado>>, path: Arc<PathBuf>) {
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
            responder(
                &mut stream,
                "431 Request Header Fields Too Large",
                "text/plain",
                "Solicitud demasiado grande",
            );
            return;
        }
    }
    let texto = match std::str::from_utf8(&datos) {
        Ok(t) => t,
        Err(_) => {
            responder(
                &mut stream,
                "400 Bad Request",
                "text/plain",
                "Solicitud invalida",
            );
            return;
        }
    };
    let partes: Vec<&str> = texto
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect();
    if partes.len() != 3 {
        responder(
            &mut stream,
            "400 Bad Request",
            "text/plain",
            "Solicitud invalida",
        );
        return;
    }
    let (metodo, destino) = (partes[0], partes[1]);
    let (ruta, consulta) = destino.split_once('?').unwrap_or((destino, ""));
    if metodo == "GET" {
        let archivo = match ruta {
            "/" => Some(("text/html", include_str!("../web/index.html"))),
            "/styles.css" => Some(("text/css", include_str!("../web/styles.css"))),
            "/app.js" => Some(("application/javascript", include_str!("../web/app.js"))),
            _ => None,
        };
        if let Some((tipo, body)) = archivo {
            responder(&mut stream, "200 OK", tipo, body);
            return;
        }
    }
    if !((metodo == "GET" && (ruta == "/api/datos" || ruta == "/api/exportar"))
        || (metodo == "POST" && (ruta == "/api/reservas" || ruta == "/api/cancelar")))
    {
        responder(
            &mut stream,
            "404 Not Found",
            "application/json",
            "{\"error\":\"Ruta no encontrada\"}",
        );
        return;
    }
    let mut estado = match compartido.lock() {
        Ok(e) => e,
        Err(_) => {
            responder(
                &mut stream,
                "500 Internal Server Error",
                "application/json",
                "{\"error\":\"Estado no disponible\"}",
            );
            return;
        }
    };
    if metodo == "GET" {
        if ruta == "/api/exportar" {
            responder(&mut stream, "200 OK", "text/csv", &estado.csv());
        } else {
            responder(&mut stream, "200 OK", "application/json", &estado.datos());
        }
        return;
    }
    let params = match parametros(consulta) {
        Ok(p) => p,
        Err(e) => {
            responder(
                &mut stream,
                "400 Bad Request",
                "application/json",
                &format!("{{\"error\":{}}}", json(&e)),
            );
            return;
        }
    };
    // El bloqueo incluye lectura, decisión, persistencia y publicación del estado.
    let mut candidato = estado.clone();
    match candidato.aplicar(ruta, &params) {
        Err(e) => responder(
            &mut stream,
            "400 Bad Request",
            "application/json",
            &format!("{{\"error\":{}}}", json(&e)),
        ),
        Ok((aceptada, mensaje)) => {
            if let Err(e) = candidato.guardar(&path) {
                eprintln!("Fallo al guardar: {}", e);
                responder(
                    &mut stream,
                    "500 Internal Server Error",
                    "application/json",
                    "{\"error\":\"No se pudo guardar. La operacion no se confirmo.\"}",
                );
                return;
            }
            *estado = candidato;
            responder(
                &mut stream,
                "200 OK",
                "application/json",
                &format!(
                    "{{\"aceptada\":{},\"mensaje\":{},\"datos\":{}}}",
                    aceptada,
                    json(&mensaje),
                    estado.datos()
                ),
            );
        }
    }
}
fn main() {
    let direccion = std::env::var("CUPOS_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let path =
        PathBuf::from(std::env::var("CUPOS_DATA").unwrap_or_else(|_| "data/cupos.tsv".into()));
    let estado = Estado::cargar(&path)
        .expect("No se pudieron cargar los datos. Conserve el archivo y revise el error.");
    let listener = TcpListener::bind(&direccion)
        .expect("Puerto ocupado. Detenga la otra instancia o cambie CUPOS_ADDR.");
    let compartido = Arc::new(Mutex::new(estado));
    let path = Arc::new(path);
    println!("Cupos Campus: http://{}", direccion);
    println!("Guardado local: {}. Ctrl+C para detener.", path.display());
    for stream in listener.incoming().flatten() {
        let s = Arc::clone(&compartido);
        let p = Arc::clone(&path);
        std::thread::spawn(move || atender(stream, s, p));
    }
}
