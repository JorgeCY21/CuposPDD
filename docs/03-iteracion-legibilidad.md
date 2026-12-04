# Iteración 3: legibilidad y adaptación a pantalla

## Intención
El organizador debe consultar talleres y operar reservas sin textos diminutos ni desplazamiento horizontal de toda la página. El diseño debe priorizar la tarea: navegación clara, información del taller, reservas y acciones. Se eliminan los lemas y adornos que compiten con esa información.

## Criterios antes de implementar
- Texto de lectura y formularios: 16 px; textos auxiliares: al menos 14 px con zoom de navegador al 100 %.
- Botones, enlaces de navegación y campos de entrada con altura mínima de 44 px.
- Comprobar anchuras de 320, 390, 768, 1024 y 1440 px sin desbordamiento horizontal del documento. No se ocultará el problema con overflow-x:hidden/clip.
- Catálogo en una, dos o tres columnas según el espacio disponible.
- Las tablas se presentan como registros apilados en pantallas estrechas, conservando responsable, código, taller, cupos, estado y acción.
- Formularios y diálogos accesibles dentro de la pantalla, con desplazamiento vertical cuando sea necesario.
- Conservar navegación, búsqueda, filtros, reserva, cancelación y exportación.
- Conservar sin cambios las cuatro funciones y sus contratos de negocio.

## Separación de evidencias PDD
Las propiedades de negocio se vuelven a comprobar con Verus y las seis mutaciones existentes. La tipografía, la geometría, la adaptación y las interacciones se validan empíricamente en navegador. Verus no demuestra que una pantalla sea legible o agradable. No se debilitan los contratos para lograr la nueva presentación.

## Resultados
Verus volvió a informar `4 verified, 0 errors`; el hash del núcleo coincide con el de la iteración 2. Las seis mutaciones fueron rechazadas. Las pruebas HTTP de persistencia, concurrencia y operaciones pasaron.

Se midieron catálogo, reservas, actividad y formulario en los cinco anchos previstos. El documento no presentó desbordamiento horizontal en las vistas comprobadas. El menor texto visible medido fue de 14 px y no se detectaron controles de los tipos comprobados con altura inferior a 44 px. El diálogo se mantuvo dentro de una ventana de 320 × 568 mediante desplazamiento vertical interno.

Se revisaron visualmente escritorio y móvil y se ejecutaron reserva rechazada, reserva válida, cancelación, búsqueda y filtro de estado. Detalle y limitaciones en `evidencias/iteracion3_interfaz.md`. La evaluación visual sigue siendo empírica.
