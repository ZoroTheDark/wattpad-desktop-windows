# mi-cliente-wattpad

Cliente de escritorio no oficial de Wattpad, desarrollado en Rust y Slint para Linux. El lector presenta HTML con litehtml y Cairo; las historias y el progreso se guardan localmente, y las descargas se cifran.

## Funciones

- Explorar y buscar historias, consultar la biblioteca y el perfil.
- Descargar historias para lectura sin conexión y guardar el progreso.
- Mantener la sesión y recibir avisos de cambios cuando el sistema tenga soporte para notificaciones.
- Escribir borradores locales.

## Requisitos comunes

- Rust estable con Cargo.
- Dependencias nativas de Cairo y GLib, instalables con el gestor de paquetes de la distribución.
- Conexión a Internet para consultar Wattpad y descargar historias.

## Linux

En Arch Linux y derivadas:

```sh
sudo pacman -S --needed rustup base-devel pkgconf openssl cairo glib2 fontconfig freetype2
rustup default stable
cargo build --release
```

En Debian/Ubuntu:

```sh
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev libcairo2-dev libglib2.0-dev libfontconfig1-dev libfreetype-dev
cargo build --release
```

El binario se genera en `target/release/mi-cliente-wattpad`.

## Ejecutar

En Linux:

```sh
./target/release/mi-cliente-wattpad
```

## Datos locales y privacidad

La aplicación almacena sesión, caché, descargas y progreso en el directorio de datos del usuario. Las historias descargadas se cifran localmente con ChaCha20-Poly1305. Este cifrado protege los archivos guardados en disco, pero no es un DRM invulnerable.

## Aviso

Este proyecto no está afiliado ni respaldado por Wattpad. Usa endpoints internos que pueden cambiar y dejar de funcionar. Respeta los términos de servicio de la plataforma y los derechos de autor de los escritores.
