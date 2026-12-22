# Perfiles de transmisión

La base son DEFAULT_OPTIONS y los valores persistidos por useOptions. Guardar crea una instantánea de las opciones actuales, sin cambiar la selección de dispositivo. La asociación opcional restringe su aplicación al dispositivo correspondiente. Aplicar sustituye las opciones de trabajo conservando el serial. Los cambios posteriores no sobrescriben automáticamente la instantánea.

Editar abre un borrador con nombre, propósito y los campos de transmisión. Guardar cambios actualiza la instantánea sin aplicarla. Para copiar opciones de trabajo avanzadas se puede confirmar Reemplazar en Perfiles. También es posible duplicar, renombrar o eliminar. La marca de coincidencia compara los valores actuales con el último perfil aplicado o con los valores predeterminados. Predeterminados usa resetOptions, que conserva dispositivo, modo y aplicación. El preset de entrada existente sigue disponible en Vídeo. No se deducen presets de calidad o latencia de la RAM.

Durante una prueba de diagnóstico se edita una copia temporal. Guardar un perfil en ese estado captura la prueba explícitamente. Los perfiles de controles evdev tienen ciclo de vida independiente.
