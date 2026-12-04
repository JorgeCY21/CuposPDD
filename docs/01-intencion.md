# Cupos PDD: intención y alcance inicial

Estado: especificación inicial y código propuesto; verificación pendiente de ejecutar.

## Problema
Un organizador de talleres necesita registrar reservas y cancelaciones sin sobrepasar el aforo ni dejar una ocupación negativa. Esta primera versión administra cantidades agregadas de un único taller; no administra identidades, pagos ni reservas individuales.

## Decisiones iniciales
- Capacidad y cantidades son enteros sin signo de 32 bits.
- La capacidad se fija al crear el taller. Se permite capacidad cero.
- El estado inicial debe satisfacer ocupados <= capacidad.
- Solicitudes de cantidad cero se rechazan.
- Reservar exactamente la disponibilidad se acepta.
- Cancelar exactamente la ocupación se acepta.
- Una operación rechazada conserva el estado.
- Las operaciones se procesarán en serie. La integración deberá proteger lectura, decisión y escritura con un mismo bloqueo.

## Contratos
R1: reserva aceptada si y solo si 0 < cantidad <= capacidad - ocupados.
R2: al aceptar una reserva, nuevos_ocupados = ocupados + cantidad.
R3: cancelación aceptada si y solo si 0 < cantidad <= ocupados.
R4: al aceptar una cancelación, nuevos_ocupados = ocupados - cantidad.
R5: al rechazar cualquier operación, nuevos_ocupados = ocupados.
R6: toda operación conserva 0 <= nuevos_ocupados <= capacidad.

El tipo u32 impide ocupación negativa en el dominio del núcleo. La API deberá rechazar negativos, decimales y entradas fuera de rango antes de invocarlo.

## Frontera de confianza prevista
La demostración cubrirá las funciones reales reservar y cancelar. La interfaz, la conversión de entradas HTTP, la inicialización del estado y la exclusión mutua requieren comprobaciones de integración. Se asume el funcionamiento del verificador, su solver, la biblioteca de verificación y el compilador. No se promete persistencia entre reinicios ni disponibilidad de red.

## Escenarios de integración que se ejecutarán
1. Capacidad 30, ocupados 28: reservar 2 acepta y devuelve 30.
2. Desde 30: reservar 1 rechaza y conserva 30.
3. Desde 30: cancelar 3 acepta y devuelve 27.
4. Desde 27: cancelar 28 rechaza y conserva 27.
5. Reservar o cancelar cero rechaza y conserva el estado.
6. API: rechazar negativos, decimales, texto y enteros fuera de u32.
7. Dos solicitudes concurrentes no deben consumir el mismo último cupo.

## Evidencia pendiente
Ejecutar Verus; registrar versión, comando, salida y hash de código. Compilar el mismo archivo verificado para integrarlo en la aplicación. Introducir mutaciones en copias temporales (rechazar una reserva válida, aceptar un exceso, sumar una cantidad incorrecta y alterar el estado al rechazar) y comprobar que Verus las rechaza por violar sus contratos. Ningún resultado se considera obtenido antes de su ejecución.

## Referencias de trabajo
- Microsoft Research. Formally verifying agent-written full-stack web apps with PDD Kit. https://www.microsoft.com/en-us/research/blog/formally-verifying-agent-written-full-stack-web-apps-with-pdd-kit/
- Verus. Instalación oficial. https://github.com/verus-lang/verus/blob/main/INSTALL.md

Este proyecto aplica el enfoque PDD con Verus. No afirma haber ejecutado los workflows del prototipo PDD Kit.
