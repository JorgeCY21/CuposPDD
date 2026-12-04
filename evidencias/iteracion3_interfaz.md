# Resultados empíricos de legibilidad y adaptación

Instancia de pruebas: servidor local separado en 127.0.0.1:8093, con datos ficticios propios. Mediciones realizadas con el navegador Chromium y zoom al 100 % mediante geometría DOM y estilos calculados. No se modificaron los contratos para obtener estos resultados.

## Catálogo

| Ventana (px) | Ancho útil del documento | Ancho de contenido | Columnas | Texto mínimo visible | Controles menores de 44 px de alto |
| --- | --- | --- | --- | --- | --- |
| 320 | 305 | 305 | 1 | 14 px | 0 |
| 390 | 375 | 375 | 1 | 14 px | 0 |
| 768 | 753 | 753 | 2 | 14 px | 0 |
| 1024 | 1009 | 1009 | 2 | 14 px | 0 |
| 1440 | 1425 | 1425 | 3 | 14 px | 0 |

La diferencia de 15 px entre ventana y documento corresponde a la barra de desplazamiento vertical.

## Reservas

| Ventana (px) | Ancho útil | Ancho de contenido | Presentación de cada registro | Texto mínimo | Controles menores de 44 px |
| --- | --- | --- | --- | --- | --- |
| 320 | 305 | 305 | Bloque en cuadrícula | 14 px | 0 |
| 390 | 375 | 375 | Bloque en cuadrícula | 14 px | 0 |
| 768 | 753 | 753 | Bloque en cuadrícula | 14 px | 0 |
| 1024 | 1009 | 1009 | Fila de tabla | 14 px | 0 |
| 1440 | 1425 | 1425 | Fila de tabla | 14 px | 0 |

En los registros apilados se conservan responsable, código, taller, cupos, estado y acción. Las cabeceras semánticas se mantienen y las etiquetas visuales de los campos proceden de data-label.

## Diálogo de reserva

Se midieron los mismos cinco anchos. No hubo desbordamiento horizontal dentro del diálogo; texto mínimo 14 px y cero controles de altura inferior a 44 px. En el caso de 320 × 568, el diálogo quedó entre y=12 e y=556, con desplazamiento vertical interno. También se inspeccionó visualmente a 390 × 844.

## Actividad

En 320, 390, 768, 1024 y 1440 px el ancho de contenido coincidió con el ancho útil de la ventana, texto mínimo 14 px y cero controles comprobados de menos de 44 px. Se usaron mensajes reales del flujo de prueba, incluidas operaciones rechazadas.

## Interacciones observadas

1. Reservar 3 cupos cuando quedan 2: rechazo visible; no cambia la ocupación.
2. Reservar 2 cupos a nombre de Prueba Diseño: confirmación CP-0014.
3. Buscar Prueba Diseño: un registro con todos sus datos.
4. Cancelar CP-0014 desde el registro móvil: cambia a Cancelada y devuelve dos cupos.
5. Filtrar Activas manteniendo la búsqueda: cero resultados y mensaje explicativo.
6. Navegar a Actividad: se observan la reserva rechazada, la confirmación y la cancelación.

## Límites

Estas mediciones son evidencia empírica sobre estos tamaños, datos y navegador. No constituyen una demostración formal de la interfaz, una auditoría completa de accesibilidad ni pruebas de todos los navegadores, lectores de pantalla o teclados móviles. La salida de Verus corresponde únicamente al núcleo de negocio.
