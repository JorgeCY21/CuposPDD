# Iteración 2: de contador de cupos a gestión de reservas

## Problemas de la primera versión
La interfaz mostraba un solo taller y modificaba cantidades agregadas sin identificar una reserva. No era posible buscar registros, cancelar uno concreto ni conservar datos al reiniciar.

## Intención de esta iteración
Un organizador debe poder seleccionar un taller, registrar a una persona responsable y su grupo, obtener un código, consultar los registros y cancelar una reserva activa. Las operaciones sobre un taller no deben modificar otro. El estado debe conservarse entre reinicios.

## Decisiones antes de implementar
- Se ofrecen tres talleres de demostración con reservas iniciales ficticias.
- Una reserva admite entre 1 y 5 cupos, siempre sujeta al aforo disponible.
- Cada registro tiene un identificador, un responsable, una cantidad y un estado activo/cancelado.
- La cancelación afecta a toda la reserva. Cancelar otra vez el mismo registro se rechaza sin liberar más cupos.
- La búsqueda y los filtros son locales en la interfaz; la fuente de datos es el servidor.
- Los cambios se guardan en un archivo local, antes de confirmar la operación. Un fallo de guardado no modifica el estado confirmado en memoria.
- La demostración sigue siendo local y de un organizador; no se agregan cuentas ni permisos.

## Propiedades y evidencias previstas
| Requisito | Comprobación |
| --- | --- |
| Reserva aceptada si y solo si 1 <= cantidad <= 5 y hay disponibilidad | Contrato de `reservar_grupo` en Verus |
| Rechazar conserva ocupación y aceptar suma exactamente la cantidad | Contrato de `reservar_grupo` en Verus |
| Cancelación aceptada si y solo si el registro está activo y la cantidad es positiva y no supera la ocupación | Contrato de `cancelar_registro` en Verus |
| Cancelar libera exactamente la cantidad y desactiva el registro | Contrato de `cancelar_registro` en Verus |
| Una reserva ya cancelada no libera cupos de nuevo | Contrato de `cancelar_registro`, mutación e integración |
| El identificador corresponde al taller y cantidad correctos | Pruebas de integración; fuera de la demostración formal |
| Lectura, decisión, guardado y escritura serializados | Prueba de concurrencia; Mutex fuera de la demostración formal |
| Guardado y recuperación conservan reservas y estados | Prueba de reinicio y validación al cargar |
| Vista, búsqueda, filtros, diálogos y CSV utilizables | Comprobación en navegador y HTTP |

## Frontera de confianza
Verus verifica el núcleo de decisión. La colección de talleres y reservas, la asociación por ID, el formato de archivo, el sistema de archivos, el protocolo HTTP, la serialización JSON y el navegador se validan mediante pruebas. La carga debe rechazar datos incoherentes en vez de descartar silenciosamente registros. No se afirma una prueba formal del almacenamiento o de la aplicación completa.

## Resultado
Verus verificó cuatro funciones con cero errores. Se ejecutaron seis mutaciones y todas fueron rechazadas por incumplir postcondiciones. Las comprobaciones HTTP pasaron: límites, entradas inválidas, reserva con nombre Unicode, aislamiento entre talleres, doble cancelación, reserva concurrente del último cupo, cancelación concurrente, CSV, reinicio, error de guardado y rechazo de almacenamiento incoherente.

En navegador se revisaron el catálogo, la reserva rechazada por aforo, una reserva válida, su cancelación, la búsqueda y el filtro con resultado vacío. Se inspeccionó la pantalla de escritorio y la disposición móvil. La integración y la interfaz siguen fuera de la demostración formal. Evidencias ejecutadas: `evidencias/iteracion2_*`.

Se añadió un workflow de GitHub Actions que repite las comprobaciones. Su configuración no equivale a una ejecución exitosa; consultar el estado real en la pestaña Actions después de publicarlo.
