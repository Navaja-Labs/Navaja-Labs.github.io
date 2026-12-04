# Navaja Labs Desktop

**Español** · [English](#english)

Aplicación de escritorio nativa de Navaja Labs, construida con **Rust + Iced**. La interfaz se dibuja con widgets de Iced: no utiliza Tauri, Electron, Chromium, HTML ni un navegador integrado.

## Características

- Interfaz propia con navegación lateral.
- Inicio, Proyectos, Releases, Documentación y Comunidad.
- Selector Español / English (español predeterminado).
- Tema oscuro y ventana redimensionable.
- Aplicación basada en Rust.

La primera versión presenta contenido integrado. Las conexiones a APIs para obtener releases y actividad en vivo se añadirán sin convertir la interfaz en una web embebida.

## Compilar

Requisitos: Rust estable y las dependencias gráficas de Iced para tu sistema.

```sh
cd desktop-app
cargo run
cargo test
cargo build --release
```

En Debian/Ubuntu instala, por ejemplo: `pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxinerama-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev`.

## English

A native Navaja Labs desktop application built with **Rust + Iced**. It renders its interface with Iced widgets and does not use Tauri, Electron, Chromium, HTML, or an embedded browser.

It includes a sidebar, Home, Projects, Releases, Documentation and Community sections, a Spanish/English selector (Spanish by default), a dark theme and a resizable native window.

The initial version uses built-in content. Live API-backed releases and activity will be added while keeping the interface fully native.

### Build

Requirements: stable Rust and Iced's native graphics development dependencies.

```sh
cd desktop-app
cargo run
cargo test
cargo build --release
```

## Release status

CI builds native executables for Linux, Windows and macOS. Platform-specific installers and application bundles will be published only after their packaging pipelines are validated.
