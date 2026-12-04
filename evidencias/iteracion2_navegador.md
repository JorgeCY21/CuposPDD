# Comprobaciones en navegador de la iteración 2

Se utilizó una instancia local separada en 127.0.0.1:8091, con archivo de demostración propio. No se modificaron las reservas del proyecto del Escritorio.

| Comprobación | Resultado observado |
| --- | --- |
| Catálogo | Tres talleres con disponibilidad 2, 14 y 0; botón del taller completo deshabilitado |
| Reserva sin aforo | Responsable Ana Demo, cantidad 3, taller 1: solicitud rechazada y ocupación conservada |
| Reserva válida | Cantidad 2: código CP-0014, ocupación 30 y confirmación visible |
| Cancelación | Diálogo muestra código, responsable y cantidad; al confirmar devuelve dos cupos y cambia estado a Cancelada |
| Búsqueda | Buscar Ana Demo muestra un registro |
| Filtro de estado | Buscar Ana Demo y filtrar Activas muestra cero registros y mensaje de estado vacío |
| Escritorio | Inspección de pantalla completa con barra lateral, métricas, tres talleres y últimas reservas |
| Pantalla estrecha | Navegación superior y talleres en disposición vertical; tablas conservan desplazamiento interno |

Esta revisión es evidencia empírica y no una demostración formal. El guardado, la concurrencia y la descarga CSV se comprobaron adicionalmente con el script de integración. El archivo de pruebas no acredita una auditoría completa de accesibilidad ni seguridad.
