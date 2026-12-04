use vstd::prelude::*;

verus! {

// El booleano indica aceptación; el entero es la ocupación resultante.
pub fn reservar(capacidad: u32, ocupados: u32, cantidad: u32)
    -> (r: (bool, u32))
    requires ocupados <= capacidad,
    ensures
        r.0 <==> (cantidad > 0 && cantidad as int <= capacidad as int - ocupados as int),
        r.0 ==> r.1 as int == ocupados as int + cantidad as int,
        !r.0 ==> r.1 == ocupados,
        r.1 <= capacidad,
{
    if cantidad > 0 && cantidad <= capacidad - ocupados {
        (true, ocupados + cantidad)
    } else {
        (false, ocupados)
    }
}

pub fn cancelar(capacidad: u32, ocupados: u32, cantidad: u32)
    -> (r: (bool, u32))
    requires ocupados <= capacidad,
    ensures
        r.0 <==> (cantidad > 0 && cantidad <= ocupados),
        r.0 ==> r.1 as int == ocupados as int - cantidad as int,
        !r.0 ==> r.1 == ocupados,
        r.1 <= capacidad,
{
    if cantidad > 0 && cantidad <= ocupados {
        (true, ocupados - cantidad)
    } else {
        (false, ocupados)
    }
}

// Limita el tamaño de cada grupo sin debilitar las reglas de aforo.
pub fn reservar_grupo(capacidad: u32, ocupados: u32, cantidad: u32)
    -> (r: (bool, u32))
    requires ocupados <= capacidad,
    ensures
        r.0 <==> (cantidad > 0 && cantidad <= 5 && cantidad as int <= capacidad as int - ocupados as int),
        r.0 ==> r.1 as int == ocupados as int + cantidad as int,
        !r.0 ==> r.1 == ocupados,
        r.1 <= capacidad,
{
    if cantidad <= 5 { reservar(capacidad, ocupados, cantidad) }
    else { (false, ocupados) }
}

// La tercera componente es el estado activo de la reserva tras la operación.
pub fn cancelar_registro(capacidad: u32, ocupados: u32, cantidad: u32, activa: bool)
    -> (r: (bool, u32, bool))
    requires ocupados <= capacidad,
    ensures
        r.0 <==> (activa && cantidad > 0 && cantidad <= ocupados),
        r.0 ==> r.1 as int == ocupados as int - cantidad as int,
        !r.0 ==> r.1 == ocupados,
        r.2 == (activa && !r.0),
        r.1 <= capacidad,
{
    if activa {
        let (aceptada, nuevos) = cancelar(capacidad, ocupados, cantidad);
        (aceptada, nuevos, !aceptada)
    } else { (false, ocupados, false) }
}

}

fn main() {
    let reserva = reservar(30, 28, 2);
    println!(
        "Reserva de 2: aceptada={}, ocupados={}",
        reserva.0, reserva.1
    );
    let exceso = reservar(30, reserva.1, 1);
    println!(
        "Reserva sin disponibilidad: aceptada={}, ocupados={}",
        exceso.0, exceso.1
    );
    let cancelacion = cancelar(30, exceso.1, 3);
    println!(
        "Cancelacion de 3: aceptada={}, ocupados={}",
        cancelacion.0, cancelacion.1
    );
}
