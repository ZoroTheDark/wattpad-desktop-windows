# Wattpad Desktop

Cliente de escritorio no oficial de Wattpad, escrito en Rust y Slint. La aplicación comparte la misma interfaz y lógica en Linux y Windows; Windows usa sus propias rutas de archivos y servicios del sistema.

## ¿Se ve y funciona igual que en Linux?

El código fuente de la interfaz y las funciones es el mismo en ambos sistemas. La ventana, sus secciones y el lector no tienen una versión separada para Windows. Aun así, no se puede garantizar que se vea **idéntica píxel por píxel**: Windows y Linux pueden dibujar fuentes, controles, emojis y ventanas de manera distinta.

La compilación de Windows todavía debe probarse en un equipo Windows. Una compilación cruzada desde Linux no pudo completarse en el entorno de desarrollo porque no dispone del compilador MSVC. Si encuentras una diferencia o un error en Windows, anota el mensaje completo y la versión de Windows para poder reproducirlo.

## Qué puede hacer la aplicación

- Iniciar sesión con una cuenta de Wattpad y consultar la información disponible de esa cuenta.
- Ver historias destacadas, buscar historias y abrir sus detalles, capítulos y perfiles públicos.
- Añadir historias a la biblioteca, descargarlas para leerlas sin conexión y continuar desde el progreso guardado.
- Leer capítulos, navegar entre ellos, consultar comentarios y ajustar el tamaño, la familia y la alineación del texto, además del tema del lector.
- Guardar un borrador de texto en el equipo.

Hay algunas limitaciones que debes conocer:

- **Crear** guarda un archivo de texto local; no publica la historia en Wattpad ni sincroniza el borrador con tu cuenta.
- La sección **Avisos** todavía no está implementada en la interfaz y muestra que estará disponible próximamente.
- Para buscar y consultar contenido de Wattpad se necesita conexión a Internet. La lectura sin conexión se limita a historias que se hayan descargado previamente.
- Wattpad puede cambiar sus servicios y endpoints. Si eso ocurre, algunas funciones en línea podrían dejar de responder hasta que se actualice el cliente.

## Compilar en Windows 10/11: guía paso a paso

Esta guía es para Windows de 64 bits en una computadora x64. La primera compilación necesita Internet y puede tardar varios minutos. No hace falta instalar Linux, GTK, Cairo, GLib, SQLite ni OpenSSL.

### 1. Instalar las herramientas de C++ de Microsoft

Rust necesita el enlazador y el SDK de Windows para crear el programa `.exe`.

1. Abre la página oficial de [Visual Studio Downloads](https://visualstudio.microsoft.com/downloads/).
2. Busca **Tools for Visual Studio** y descarga **Build Tools for Visual Studio**. También puedes instalar Visual Studio Community si ya lo tienes; no necesitas abrir el editor para compilar esta aplicación.
3. Abre el instalador que descargaste. Si Windows pregunta si permites hacer cambios, acepta para continuar la instalación.
4. En la lista de cargas de trabajo, marca **Desarrollo para el escritorio con C++** (*Desktop development with C++*).
5. Comprueba que estén seleccionados **MSVC x64/x86 build tools** y un **Windows 10 SDK** o **Windows 11 SDK**. El instalador suele seleccionarlos automáticamente con esa carga de trabajo.
6. Pulsa **Instalar** y espera a que termine. Puede ocupar varios gigabytes.

La guía oficial de Rust explica estos requisitos y los componentes equivalentes en [MSVC prerequisites](https://rust-lang.github.io/rustup/installation/windows-msvc.html). Si el instalador de Rust ofrece instalar automáticamente los requisitos de Visual Studio, puedes aceptar esa opción en lugar de hacer los pasos anteriores.

### 2. Instalar Rust

1. Abre [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install) y descarga el instalador de Rust para Windows.
2. Ejecuta `rustup-init.exe`.
3. Cuando aparezca una ventana de terminal con opciones, elige la instalación estándar (normalmente la opción `1`) y deja la cadena predeterminada **MSVC**. Si pregunta si quieres instalar los requisitos de Visual Studio, acéptalo si todavía no los instalaste en el paso anterior.
4. Cuando termine, cierra las ventanas de terminal que ya estuvieran abiertas. Abre una nueva para que Windows encuentre los comandos de Rust.

La instalación estándar de Rust para Windows usa MSVC, que es el destino esperado por esta guía. Puedes consultar la [guía de instalación de Rust para Windows](https://rust-lang.github.io/rustup/installation/windows.html).

### 3. Comprobar que Rust quedó instalado

Abre **Terminal** o **PowerShell** desde el menú Inicio. Escribe cada comando y pulsa Enter:

```powershell
rustc --version
cargo --version
rustup show
```

Los dos primeros deben mostrar un número de versión. En la salida de `rustup show`, busca una cadena que termine en `-pc-windows-msvc`, normalmente `x86_64-pc-windows-msvc`. Si Windows dice que no reconoce `rustc` o `cargo`, cierra y vuelve a abrir PowerShell. Si sigue ocurriendo, reinicia Windows y prueba otra vez.

### 4. Abrir la carpeta del proyecto

Necesitas tener el código fuente del proyecto en Windows, ya sea como una carpeta descargada o extraída de un archivo ZIP. Si todavía no lo tienes, descarga el código fuente desde el lugar donde se distribuye este proyecto y extrae el ZIP con el Explorador de archivos.

1. Abre esa carpeta en el Explorador de archivos.
2. Entra en la carpeta del proyecto: debe contener `Cargo.toml`, `Cargo.lock` y las carpetas `src` y `ui`.
3. Haz clic en la barra de direcciones del Explorador, escribe `powershell` y pulsa Enter. También puedes hacer clic derecho en la carpeta y elegir **Abrir en Terminal**.
4. En la ventana que se abre, escribe `dir` y pulsa Enter. Asegúrate de que la lista muestre `Cargo.toml`.

Si `Cargo.toml` no aparece, la terminal está en otra carpeta. Vuelve al Explorador y abre PowerShell desde la carpeta correcta.

### 5. Compilar la aplicación

En esa ventana de PowerShell, ejecuta:

```powershell
cargo build --release
```

La primera vez, Cargo descargará las bibliotecas del proyecto y después las compilará. Mantén abierta la ventana y espera a que vuelva a aparecer el indicador de PowerShell. Si termina correctamente, se habrá creado:

```text
target\release\mi-cliente-wattpad.exe
```

### 6. Abrir la aplicación

Desde la misma ventana de PowerShell, ejecuta:

```powershell
.\target\release\mi-cliente-wattpad.exe
```

También puedes abrir la carpeta `target\release` en el Explorador y hacer doble clic en `mi-cliente-wattpad.exe`. No se crea un instalador ni un acceso directo automáticamente: el resultado de estos pasos es el ejecutable.

### 7. Usar la aplicación por primera vez

1. Inicia la aplicación y escribe tu usuario o correo electrónico y contraseña de Wattpad para iniciar sesión.
2. Usa la barra inferior para abrir **Inicio**, **Buscar**, **Biblioteca**, **Crear**, **Perfil** o **Avisos**.
3. En **Buscar**, abre una historia para consultar sus detalles. Desde ahí puedes abrir capítulos o añadirla a tu biblioteca.
4. Descarga una historia mientras tengas conexión si quieres leerla más tarde sin conexión.
5. En el lector, usa los controles de capítulo y las opciones de lectura disponibles.

La aplicación no está afiliada a Wattpad. El inicio de sesión se envía a los servicios de Wattpad para autenticar la cuenta y el cliente conserva cookies de sesión en los datos locales descritos abajo. Usa únicamente una compilación que hayas obtenido de una fuente en la que confíes.

## Datos guardados en Windows

La sesión, la base de datos local, el progreso, las preferencias del lector y las historias descargadas se guardan dentro de:

```text
%LOCALAPPDATA%\mi-cliente-wattpad
```

Para abrir esa ubicación, pulsa `Windows + R`, escribe `%LOCALAPPDATA%\mi-cliente-wattpad` y pulsa Enter. Las historias descargadas se cifran localmente con ChaCha20-Poly1305. Esto protege los archivos almacenados, pero no es un DRM invulnerable.

El borrador creado desde la sección **Crear** se guarda como `borrador_historia.txt` en la carpeta de trabajo desde la que se abrió el programa. El borrador es texto sin cifrar; conserva una copia si la necesitas.

## Solución de problemas en Windows

- **`cargo` o `rustc` no se reconoce:** cierra PowerShell, abre una ventana nueva y vuelve a intentarlo. Si no funciona, reinicia Windows y comprueba que Rust se instaló correctamente.
- **No se encuentra `link.exe`, el enlazador o el SDK:** vuelve al instalador de Visual Studio, pulsa **Modificar** y añade la carga **Desarrollo para el escritorio con C++**, las herramientas MSVC x64/x86 y un SDK de Windows.
- **`could not find Cargo.toml`:** abre PowerShell desde la carpeta raíz del proyecto, donde están `Cargo.toml`, `src` y `ui`.
- **La compilación falla al descargar paquetes:** comprueba la conexión a Internet y vuelve a ejecutar `cargo build --release`.
- **La app abre, pero no carga contenido de Wattpad:** comprueba la conexión y vuelve a iniciar sesión. También puede ser un cambio temporal o permanente en los servicios de Wattpad.
- **Windows muestra una advertencia de seguridad:** confirma que descargaste el código o ejecutable desde una fuente de confianza. No desactives Microsoft Defender para ejecutar archivos de origen desconocido.

## Compilar en Linux

Se requiere Rust estable, un compilador C y las dependencias de Slint del sistema.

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

El ejecutable se genera en `target/release/mi-cliente-wattpad`.

## Aviso

Este proyecto no está afiliado ni respaldado por Wattpad. Usa servicios y endpoints de Wattpad que pueden cambiar. Respeta sus términos de servicio y los derechos de autor de los escritores.
