# Cupos PDD — inicio del proyecto

Aplicación demostrativa de reserva de cupos para talleres universitarios.

## Estado real
El núcleo fue verificado y compilado con Verus: `2 verified, 0 errors`. Se incluye API HTTP, interfaz web y pruebas de integración ejecutadas. Verus verifica las funciones reservar y cancelar; la interfaz y la integración quedan fuera de la prueba formal. Resultados y hash del núcleo en `evidencias/`.

## Iniciar la aplicación web

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\iniciar.ps1
```

Abrir http://127.0.0.1:8080. El script verifica y compila el servidor con el mismo módulo `src/cupos.rs`. Ctrl+C detiene el servidor. Capacidad inicial: 30; ocupación inicial: 28. El estado reside en memoria y se reinicia al detener el servidor. El historial se vacía al recargar la pantalla.

Pruebas HTTP (con el binario ya compilado): `python scripts/probar_integracion.py`. La prueba usa su propia instancia en un puerto temporal y comprueba entradas inválidas, límites, conservación del estado y dos reservas simultáneas del último cupo. No se ha realizado revisión visual en navegador.

Pruebas de mutaciones: `python scripts/probar_mutaciones.py --verus tools/verus-x86-win/verus.exe`. Resultado observado: cuatro defectos controlados rechazados por Verus. Las copias defectuosas son temporales y no alteran el núcleo original.

Repositorio: https://github.com/JorgeCY21/CuposPDD

La inicialización, el parser HTTP y el Mutex del servidor se validan empíricamente. Se aplica PDD con Verus, sin afirmar uso de los workflows del prototipo PDD Kit. El servidor es una demostración local y no está preparado para exponerse a Internet.

## Primer paso en Windows
Descomprimir el proyecto y abrir una terminal PowerShell en esta carpeta. Ejecutar:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\preparar.ps1
```

El script descarga la publicación estable de Verus desde su repositorio oficial dentro de tools y comprueba si Rustup está disponible. Si falta, abre la página oficial e indica cómo continuar. No instala compiladores del sistema ni cambia el PATH.

Una vez instalado Rustup, volver a ejecutar el script. Verus indicará la versión exacta de Rust requerida; instalarla con el comando que muestre. Luego ejecutar:

```powershell
.\tools\verus-x86-win\verus.exe .\src\cupos.rs
```

Si el paquete oficial utiliza otra carpeta, usar la ruta que imprima preparar.ps1. Compartir la salida completa para continuar. No atribuir resultados de prueba o demostración a este paquete hasta ejecutar las herramientas.

## Próximas etapas
1. Revisar los contratos y resultados del núcleo.
2. Revisar visualmente la interfaz web conectada al núcleo verificado.
3. Comprobar mutaciones y completar evidencia reproducible.
4. Preparar informe técnico y guion de video de máximo tres minutos.
5. Publicar el repositorio y registrar los enlaces reales de entrega.
