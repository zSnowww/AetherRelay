# Graphite Mint Flat UI

La fuente de verdad son las variables de `src/styles/base.css` y la composición de `graphite.css`. Se usa la fuente del sistema, monospace para datos técnicos y cifras tabulares. Fondo #111315, navegación #181B1E, superficie #1C2023, elevación #22262A, borde #303539 y acento #78D8B1. El nombre interno --lime conserva compatibilidad con las hojas de componentes. useTheme cambia únicamente acento y selección. El éxito, la advertencia y el error disponen de tokens independientes.

La unidad base es 4 px, con separación habitual de 12 px y relleno de 20 px. Radios de 8 y 12 px. Los botones activos tienen indicador lateral o selector marcado. Se respeta reduced motion. Los menús usan base-select donde existe soporte y el selector del sistema en los demás WebViews. Los diálogos comparten useDialogFocus. Cerrar procesos y eliminar perfiles requiere confirmación explícita.

Reutilizar Sidebar, PrefRow, ProcessTable, LogConsole y ConfirmModal. Las visualizaciones tienen que diferenciar una lectura cero de una ausente. No hay logotipo nuevo.

## Auditoría visual previa a Flat

Se inspeccionaron las [capturas de la primera iteración](screens/initial/), los componentes React y las hojas de estilo. La navegación y las acciones persistentes cumplen funciones distintas del documento desplazable y deben conservarse. El título global ya identifica la vista.

| Área | Problema observado | Decisión |
| --- | --- | --- |
| Sesión | Tres paneles y opciones con aspecto de tarjetas. Valores repetidos al expandir. | Fila de dispositivo, selector único, controles básicos visibles y opciones por grupos. |
| Mapeador | Filas independientes, sin encabezados y con scroll interior. | Tabla de bindings con encabezados y barra de herramientas. |
| Dispositivos | Marco exterior, ayuda y vacío con bordes, tarjetas de herramientas. | Lista continua, guía desplegable y franja técnica. |
| Rendimiento | Memoria en bloques altos, insignias, iconos y encabezados repetidos. | Indicadores compartidos y tablas abiertas con herramientas alineadas. |
| Perfiles | Formulario en panel y acciones dispersas. | Editor plano y entidades compactas. |
| Diagnóstico | Título triplicado, métricas con fondos, brillos y pruebas anidadas. | Franja de lecturas, formulario, incidencias y consola diferenciada. |
| Configuración | Pestañas en dos líneas, encabezados con iconos y categorías en cajas. | Índice vertical y filas sin tarjetas. |
| Interacciones | Diálogos con tarjetas explicativas, radios y tipografías dispares. | Mantener superficie temporal y aplanar su contenido. |

El nombre anterior persiste en identificadores de compatibilidad y en un componente de marca en desuso. Se conserva el comando real del atajo. La vista nativa permite comparar un dispositivo conectado frente al estado sin IPC del navegador.

## Reglas de composición

1. El documento se dibuja directamente sobre el fondo. El encabezado, el contenido desplazable y el pie ocupan filas distintas. Los formularios tienen un límite de lectura de 1120 px. Las tablas y la consola utilizan el ancho disponible.
2. La barra lateral, la barra de acciones y la consola delimitan zonas de trabajo. El contenido de una categoría se organiza con títulos, espacio y alineación. Un divisor solo marca cambios de grupo o filas contiguas.
3. Los controles usan altura de 36 px o 32 px con densidad compacta. Los selectores, inputs y segmentos admiten radios de 6 a 8 px. Un estado seleccionado se reconoce por la marca lateral, el radio o la marca de verificación.
4. Las superficies elevadas y las sombras se reservan para diálogos, menús y notificaciones temporales. La consola tiene desplazamiento propio para seguir la salida sin desplazar toda la vista. Los mensajes vacíos se integran en el documento.

| Elemento | Implementación |
| --- | --- |
| Formularios | StreamFields comparte opciones de Sesión y del editor de perfiles. Una columna por campo cuando cabe y redistribución automática al reducir el espacio. |
| Preferencias | Índice vertical y PrefRow con control alineado al extremo. En espacio reducido el control pasa debajo del texto. |
| Entidades | DeviceList y Profiles usan filas independientes. Detalles y opciones técnicas son desplegables. |
| Memoria | MemoryIndicator comparte formato GiB/MiB, porcentaje y progreso. Una muestra ausente no dibuja una barra. |
| Tablas | ProcessTable y tabla de asignaciones con encabezados, acciones explícitas y separadores. Sin tarjetas por proceso o tecla. |
| Diagnóstico | Cuatro lecturas compactas, dos por fila en espacios reducidos, metadatos en línea e incidentes cronológicos. LogConsole admite filtros y acciones en el encabezado. |

Los tamaños de espacio definidos son 4, 8, 12, 16, 20, 24 y 32 px. Texto principal #F1F3F5, secundario #A1A7AE. Reservar el terciario #737A82 para límites y detalles no textuales. Hover #2A2F33, selección #293A33, divisor #25292D, acento al pasar el cursor #91E5C2 y al presionar #5EBC98. Éxito #78D8B1, aviso #E5B86B, error #E4777D e información #859AC5. Evitar gradientes, resplandores y animación ornamental.
