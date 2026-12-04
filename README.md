# Cupos Campus · PDD

Aplicación local para organizar reservas en talleres universitarios. Desarrollada siguiendo el enfoque Proof-Driven Development: intención, contratos, implementación verificada, pruebas de integración, mutaciones y comprobación continua.

## Funcionalidades

- Catálogo de tres talleres con categoría, fecha, lugar y disponibilidad real.
- Reserva identificada por código, responsable y cantidad (entre 1 y 5 cupos).
- Cancelación de un registro completo, sin liberar cupos dos veces.
- Búsqueda por responsable o código; filtros por taller y estado.
- Actividad de operaciones aceptadas y rechazadas.
- Exportación CSV de todas las reservas, incluidas las canceladas.
- Almacenamiento local conservado entre reinicios y comprobación de coherencia al cargar.
- Interfaz adaptable a escritorio y celular, sin descargar fuentes o imágenes externas.

Los nombres y talleres precargados son ficticios. Los datos de trabajo se generan en `data/cupos.tsv`; no se incluyen en Git. No se agregan cuentas ni autenticación: es una demostración académica para un organizador en su equipo.

## Ejecutar en Windows

Requisitos: Rustup, herramientas de enlace C++, Rust `1.100.0-x86_64-pc-windows-msvc` y Verus `0.2026.11.29.f823b28` en `tools/verus-x86-win`.

Si todavía no está preparado el entorno, ejecutar `scripts/preparar.ps1`. Su descarga utiliza la publicación estable disponible en ese momento: si difiere de la versión de este proyecto, instalar la toolchain que indique Verus. El workflow de CI utiliza las versiones fijas anteriores.

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
rustup toolchain install 1.100.0-x86_64-pc-windows-msvc --profile minimal
powershell -ExecutionPolicy Bypass -File .\scripts\iniciar.ps1
```

Abrir http://127.0.0.1:8080. El script verifica y compila antes de iniciar. Ctrl+C detiene el servidor. No ejecutar dos instancias sobre el mismo archivo de datos. Si un archivo no es válido, el servidor se detiene y lo conserva: revisar el error y guardar una copia antes de corregirlo. Para iniciar una demostración nueva, detener el servidor y mover el archivo de datos a una copia de respaldo.

## Dónde interviene PDD

| Etapa | Artefacto o comprobación |
| --- | --- |
| Intención y decisiones de la primera versión | `docs/01-intencion.md` |
| Nueva intención y propiedades de la iteración 2 | `docs/02-iteracion-reservas.md` |
| Contratos y código de decisión | `src/cupos.rs` |
| Aplicación que invoca ese mismo núcleo | `src/servidor.rs` |
| Prueba mecánica | Verus: `4 verified, 0 errors` |
| Pruebas para lo que no cubre la demostración | `scripts/probar_integracion.py` |
| Defectos controlados detectados por contratos | `scripts/probar_mutaciones.py` |
| Verificación continua | `.github/workflows/verificar.yml` |

Las cuatro funciones verificadas son `reservar`, `cancelar`, `reservar_grupo` y `cancelar_registro`. La prueba parte de `ocupados <= capacidad`. Los contratos establecen aceptación en ambos sentidos, cantidades resultantes, conservación ante rechazo, límite de cinco cupos y estado activo tras cancelar. El servidor utiliza `reservar_grupo` y `cancelar_registro`, que componen las funciones básicas.

Verus verifica esas decisiones; la asociación entre ID, taller y cantidad, las colecciones, el Mutex, el almacenamiento, el protocolo HTTP, JSON, CSV y la interfaz quedan fuera de la demostración formal. Se validan con pruebas y revisión visual. El guardado publica el estado en memoria solo tras escribir el archivo; no se afirma una garantía de durabilidad frente a corte de energía, ni una prueba formal del sistema de archivos.

Se aplica el enfoque PDD con Verus. No se afirma haber ejecutado el prototipo PDD Kit ni sus workflows. El servidor HTTP es local y mínimo; no está preparado para exponerse a Internet.

## Reproducir las comprobaciones

Después de compilar, detener la instancia principal y ejecutar:

```powershell
python scripts/probar_integracion.py
python scripts/probar_mutaciones.py --verus tools/verus-x86-win/verus.exe
node --check web/app.js
```

La integración crea su propio archivo temporal y puerto, sin alterar las reservas del usuario. Comprueba estados válidos, cantidades cero y fuera de rango, límite por grupo, aforo, entradas mal codificadas o duplicadas, Unicode, aislamiento entre talleres, cancelación repetida, concurrencia, CSV, recuperación tras reinicio y fallo de escritura. También comprueba que datos incoherentes impidan iniciar sin descartarlos silenciosamente.

Las seis mutaciones incluyen los cuatro defectos del núcleo inicial y dos defectos de las reglas nuevas: ignorar el máximo de cinco y cancelar registros inactivos. Es una comprobación de sensibilidad; no cubre exhaustivamente todos los defectos posibles.

## API de la iteración 2

| Método | Ruta | Resultado |
| --- | --- | --- |
| GET | `/api/datos` | Talleres, reservas y últimas 40 operaciones |
| POST | `/api/reservas?taller=1&nombre=Ana&cantidad=2` | Registrar reserva identificada |
| POST | `/api/cancelar?id=14` | Cancelar registro completo |
| GET | `/api/exportar` | CSV de todas las reservas |

Las operaciones válidas devuelven HTTP 200 con `aceptada`, `mensaje` y `datos`. Una regla de negocio puede rechazar una solicitud bien formada: devuelve `aceptada: false`. Entradas inválidas devuelven HTTP 400. Un fallo de guardado devuelve HTTP 500 y conserva el estado confirmado. La API reemplaza los endpoints agregados de la primera versión.

## Evidencias

Los archivos `evidencias/iteracion2_*` registran las ejecuciones actuales y los hashes del código correspondiente. Los archivos sin ese prefijo documentan la primera versión (dos funciones, cuatro mutaciones). No deben interpretarse como resultados de la versión actual.

El workflow de GitHub Actions está configurado para verificar cada push y pull request. Solo una ejecución efectivamente completada en Actions constituye evidencia de CI; el archivo YAML por sí solo no acredita un resultado.

## Referencias

- [Microsoft Research: Formally verifying agent-written full-stack web apps with PDD Kit](https://www.microsoft.com/en-us/research/blog/formally-verifying-agent-written-full-stack-web-apps-with-pdd-kit/).
- [GitHub Next: PDD Kit](https://githubnext.com/projects/pdd-kit/).
- [Verus: instalación oficial](https://github.com/verus-lang/verus/blob/main/INSTALL.md).

Repositorio: https://github.com/JorgeCY21/CuposPDD
