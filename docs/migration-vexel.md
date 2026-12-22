# Migración de AetherRelay a Vexel

La ventana, el producto de Tauri y la interfaz muestran Vexel. Se mantiene 0.3.0 durante el desarrollo. No hay nueva publicación ni migración destructiva.

| Recurso | Continuidad |
| --- | --- |
| Identificador | dev.zsnow.aetherrelay |
| Ejecutable, paquete y socket | aether-relay, aether-relay-ipc.sock |
| WebView | aether-relay-options, aether-locale y aether-theme-color en el mismo origen |
| Directorio de datos de Tauri | mapper-profiles/ y tuning-ledger.json |
| Datos añadidos | vexel.profiles.v1, vexel.selectedProfile, vexel.aliases, vexel.compact y vexel.dense en localStorage |
| Actualizaciones | Se conserva el repositorio zSnowww/AetherRelay, su endpoint y clave de firma |

Graphite Mint se aplica en ausencia de una preferencia guardada. El selector lime sigue disponible. Las claves nuevas se pueden ignorar al volver al frontend anterior. Los alias y asociaciones usan el serial local, por lo que USB y TCP pueden aparecer como dispositivos separados.

La marca de la barra lateral es tipográfica. Los iconos de distribución siguen en src-tauri/icons, declarados en tauri.conf.json. Se conserva el recurso de espejo aportado previamente. Antes de publicar, comprobar cambios de nombre de paquete, rutas de instalación, accesos directos, reglas de ventana por título y actualización sobre una instalación anterior en cada plataforma. El identificador estable por sí solo no garantiza esa transición.
