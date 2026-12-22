# Auditoría y validación

## Fase 0

La arquitectura y los comandos se detallan en architecture.md. DeviceList y WirelessAdbModal gestionan selección, recuperación del servidor, mDNS, TCP y emparejamiento. SettingsPanel combina scrcpy con activación Android y NativeMapperPanel (evdev en Linux). Los perfiles del mapeador son independientes de los parches de opciones de transmisión. PreferencesPanel reúne idioma, paleta, codificadores y actualizador. PerformancePanel mezcla muestras con cierres y ajustes Android. system.rs limita la administración local a Linux. DiagnosticsPanel reúne sondeos, incidentes, pruebas, exportación y consola. Hay pruebas Rust y comprobación TypeScript.

El ancho máximo de 1160 px, navegación desplazable, etiquetas de 9 px, pie fuera de vista, colores duplicados, referencia Alt fija y resolución 2560 etiquetada 4K dificultan la lectura. La detección inicial y la consulta del mapeador se duplican. Plan secuencial con verificación de tipos por etapa, revisión de IPC, pruebas Rust y comparación visual final.

[Captura previa](screens/before.png). Linux, Chromium sin IPC, exportación local 1280×720, perfil limpio. Una carga, lectura CDP tras 700 ms y otros 2 s en reposo. Antes, loadEventEnd 324 ms, heap JS usado 3853412 bytes y 7.38 ms de tareas durante 2 s. adb devices con servidor iniciado tardó 18 ms y detectó un equipo autorizado. Estas muestras no representan RSS ni CPU del escritorio.

## Comparación de Graphite Mint con Flat UI

La primera columna de medidas corresponde a la primera implementación Graphite Mint, conservada antes del refinamiento. La captura verde de la fase 0 corresponde al producto original. No hay una serie nativa de ese producto que permita comparar las tres versiones.

| Chromium a 1280×720 | Graphite Mint | Flat UI |
|---|---:|---:|
| Carga hasta loadEventEnd | 211,6 ms | 214,3 ms |
| Heap JS usado | 3 720 056 B | 3 633 532 B |
| Tiempo de tareas en 2 s de reposo | 6,76 ms | 8,52 ms |
| Entrada a Rendimiento | 33 ms | 33 ms |
| Tabla del equipo con 60 procesos | 51 ms | 54 ms |
| Entrada a Diagnósticos sin sesión | 34 ms | 32,5 ms |
| Actualización de muestras y consola en 7,5 s | 240,93 ms | 240,50 ms |

Las primeras tres filas son medianas de cinco cargas alternadas por versión en páginas nuevas sin IPC. Se consultó CDP tras 700 ms y tras otros 2 s. Las tres siguientes miden seis recorridos hasta dos callbacks de requestAnimationFrame, con la misma instantánea de procesos de Linux suministrada por un adaptador de prueba. La última fila mide TaskDuration una vez por versión con 60 muestras y 300 entradas rotatorias simuladas, verificando que se mostró la última línea tras cinco ciclos. Incluye tareas de toda la página y no aísla el coste de cada indicador ni el de ADB.

### Escritorio Linux

Tauri de depuración con la exportación estática, perfil aislado, Xvfb a 1080×760 y teléfono autorizado por USB. Se desactivaron el audio, teclado, ratón, mantener despierto y decodificación por hardware solo en la copia de prueba. Primera comparación antes de eliminar el aviso duplicado de incidencias.

| Una ejecución por versión | Graphite Mint | Flat UI |
|---|---:|---:|
| RSS de la aplicación a los 8 s | 139 844 KiB | 144 764 KiB |
| RSS de WebKit Network | 56 476 KiB | 58 060 KiB |
| RSS de WebKit Web | 166 576 KiB | 173 252 KiB |
| CPU de los tres procesos en 4 s de reposo | 0,01 s | 0,01 s |
| Clic hasta detectar ventana de scrcpy | 2,233 s | 2,668 s |

El RSS puede contar páginas compartidas varias veces. El aumento de memoria y los 435 ms adicionales de apertura requieren seguimiento. Otras ejecuciones Flat tardaron 1,828 s y 2,659 s. Esta última confirmó un único aviso por incidencia tras la corrección, con RSS de 151 160 KiB para la aplicación y 0,02 s de CPU conjunta. La carga concurrente y el tamaño de muestra impiden atribuir las diferencias al diseño. El sondeo de ventana cada 100 ms no mide el primer fotograma. Los FPS de captura tampoco miden presentación ni latencia de extremo a extremo. No se midió CPU sostenida con vídeo ni el arranque en una compilación nativa de distribución.

## Validación

- Se verificaron tipos durante las fases, compilación estática con `npm run build`, compilación de Rust y 50 pruebas con `cargo test --lib` desde src-tauri.
- Se revisaron siete tamaños en seis vistas y tres configuraciones de idioma y escala, sin desbordamiento horizontal detectado. Se usaron 780×650, 1024×600, 1280×720, 1366×768, 1920×1080, 2560×1440 y 3840×2160 en Chromium, con español a 1×, inglés a 1,25× y chino a 2×. La escala simulada no cubre todos los gestores de ventanas. También se comprobaron las secciones de preferencias, opciones avanzadas y vinculación.
- Se simularon ADB ausente, lista vacía, dispositivo sin autorización y desconectado. Se comprobó el bloqueo del inicio. Para repetir la prueba de perfiles, foco y preferencias, servir out en localhost y ejecutar el siguiente ejemplo con Chromium disponible.

```sh
temp=$(mktemp -d)
npm install --prefix "$temp" playwright-core
cp scripts/desktop-smoke.mjs "$temp/"
VEXEL_URL=http://127.0.0.1:8154 node "$temp/desktop-smoke.mjs"
```

- En Linux se comprobó la detección USB, el inicio de scrcpy 5.1, la navegación sin cortar la sesión, telemetría, registro de incidencias, consola, parada manual y tablas reales de Android y del equipo. Se corrigió una consulta pendiente que podía indicar fallo tras una parada intencional.
- Xvfb produjo [errores de VA-API](screens/xvfb-vaapi.png) con selección automática. La decodificación por software evitó esos errores en la prueba. Queda pendiente validar aceleración en una pantalla física.
- No se probaron Windows ni macOS, sesiones largas, emparejamiento Wi-Fi real, escritura y reversión de ajustes Android, cierre de procesos del usuario, activación externa, entrada evdev real, actualizador ni descarga nativa del informe.

## Comparación visual

Las capturas de Chromium reflejan el entorno sin backend. Las capturas nativas muestran la aplicación con USB. Se excluyen del repositorio las listas reales de procesos y aplicaciones.

| Vista | Graphite Mint | Flat UI |
|---|---|---|
| session | [Antes](screens/initial/session.png) | [Después](screens/session.png) |
| direct | [Antes](screens/initial/direct.png) | [Después](screens/direct.png) |
| mapper | [Antes](screens/initial/mapper.png) | [Después](screens/mapper.png) |
| devices | [Antes](screens/initial/devices.png) | [Después](screens/devices.png) |
| pair | [Antes](screens/initial/pair.png) | [Después](screens/pair.png) |
| overview | [Antes](screens/initial/overview.png) | [Después](screens/overview.png) |
| android | [Antes](screens/initial/android.png) | [Después](screens/android.png) |
| computer | [Antes](screens/initial/computer.png) | [Después](screens/computer.png) |
| profiles | [Antes](screens/initial/profiles.png) | [Después](screens/profiles.png) |
| editor | [Antes](screens/initial/editor.png) | [Después](screens/editor.png) |
| confirm | [Antes](screens/initial/confirm.png) | [Después](screens/confirm.png) |
| diagnostics | [Antes](screens/initial/diagnostics.png) | [Después](screens/diagnostics.png) |
| console | [Antes](screens/initial/console.png) | [Después](screens/console.png) |
| settings | [Antes](screens/initial/settings.png) | [Después](screens/settings.png) |
| pref1 | [Antes](screens/initial/pref1.png) | [Después](screens/pref1.png) |
| pref2 | [Antes](screens/initial/pref2.png) | [Después](screens/pref2.png) |
| pref3 | [Antes](screens/initial/pref3.png) | [Después](screens/pref3.png) |
| pref4 | [Antes](screens/initial/pref4.png) | [Después](screens/pref4.png) |
| pref5 | [Antes](screens/initial/pref5.png) | [Después](screens/pref5.png) |
| pref6 | [Antes](screens/initial/pref6.png) | [Después](screens/pref6.png) |
| pref7 | [Antes](screens/initial/pref7.png) | [Después](screens/pref7.png) |
| desktop | [Antes](screens/initial/desktop.png) | [Después](screens/desktop.png) |
| live-diagnostics | [Antes](screens/initial/live-diagnostics.png) | [Después](screens/live-diagnostics.png) |

También se documentaron la [configuración avanzada](screens/advanced.png), [conexión USB](screens/usb.png), [transmisión](screens/active.png), [incidencia](screens/incident.png), [consola activa](screens/logs.png), [parada](screens/stopped.png) y [memoria](screens/resources.png).
