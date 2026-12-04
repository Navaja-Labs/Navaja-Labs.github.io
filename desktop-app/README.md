# Navaja Labs Desktop

**Español** · [English](#english)

Aplicación de escritorio **nativa e independiente**, construida con Rust + Iced. La interfaz se dibuja con widgets nativos de Iced; no utiliza Tauri, Electron, Chromium, HTML, JavaScript web ni un navegador integrado.

## Qué incluye

- Interfaz propia con navegación lateral y cinco secciones.
- Catálogo local de proyectos con búsqueda y fichas de detalle.
- Guía integrada para ejecutar, compilar y contribuir.
- Español predeterminado e inglés seleccionable.
- Preferencia de idioma persistida en el directorio de configuración del sistema.
- Tema oscuro y ventana redimensionable.
- Enlaces externos abiertos únicamente cuando el usuario pulsa un botón.
- Modo offline: la aplicación inicia y sus secciones locales funcionan sin conexión.

## Independencia y conectividad

El catálogo, las descripciones, la navegación y la documentación están incluidos en el ejecutable. No se carga la web de Navaja Labs ni se contacta con GitHub en segundo plano. La sección Releases explica que los datos publicados requieren abrir GitHub de forma explícita; el resto de la aplicación continúa funcionando offline.

La aplicación no es una web empaquetada: no contiene un servidor web ni un motor de navegador.

## Compilar desde el código fuente

Requisitos: Rust estable y las dependencias gráficas de Iced para tu sistema.

```sh
cd desktop-app
cargo test
cargo run
cargo build --release
```

En Debian/Ubuntu instala, por ejemplo:

```sh
sudo apt install pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxinerama-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev
```

El ejecutable se genera en `target/release/`.

## Paquetes de CI

GitHub Actions prueba y compila para Linux x86_64, Windows x86_64 y macOS Apple Silicon. Cuando el workflow termina correctamente, publica artefactos portables:
- Linux: `tar.gz`
- Windows: `zip`
- macOS Apple Silicon: `tar.gz`

Estos paquetes contienen el ejecutable, no instaladores del sistema. No se deben considerar validados hasta que las ejecuciones de CI terminen correctamente.

## English

A **standalone native desktop application** built with Rust + Iced. Its interface is rendered with Iced widgets; it does not use Tauri, Electron, Chromium, HTML, web JavaScript, or an embedded browser.

### Features

- Custom sidebar and five native sections.
- Bundled local project catalog with search and detail cards.
- Built-in guide for running, building and contributing.
- Spanish by default, with an English option.
- Language preference persisted in the operating system configuration directory.
- Dark theme and resizable window.
- External links open only after an explicit user action.
- Offline operation: the app starts and its local sections remain usable without a network connection.

### Independence and connectivity

The catalog, descriptions, navigation and documentation are bundled with the executable. The app does not load the Navaja Labs website or contact GitHub in the background. Published release data requires explicitly opening GitHub; all other app sections continue to work offline.

This is not a packaged website: it contains no web server or browser engine.

### Build from source

Requirements: stable Rust and Iced's native graphics development dependencies.

```sh
cd desktop-app
cargo test
cargo run
cargo build --release
```

The executable is generated in `target/release/`.

### CI packages

GitHub Actions tests and builds Linux x86_64, Windows x86_64 and macOS Apple Silicon. Successful workflow runs upload portable `tar.gz` / `zip` artifacts. These are executable archives, not OS installers, and should not be considered validated until CI completes successfully.
