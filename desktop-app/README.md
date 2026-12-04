# Navaja Labs Desktop

**English** · [Español](#español)

A standalone desktop window for the official [Navaja Labs website](https://navaja-labs.github.io/), built with Tauri 2. It opens the live website without browser tabs or address bar and uses the Navaja Labs mark as its application icon.

## Platforms

- Linux: AppImage, Debian package and RPM
- Windows: NSIS installer and MSI
- macOS: DMG

The application needs an internet connection because the website is served from GitHub Pages. Website updates are available automatically without rebuilding the desktop shell.

## Build

Requirements: Rust, Node.js, and the native Tauri prerequisites for your operating system.

```sh
npm install
npx tauri icon ../assets/favicon.svg
npm run tauri build
```

## Español

Aplicación de escritorio independiente para el sitio oficial de [Navaja Labs](https://navaja-labs.github.io/), construida con Tauri 2. Abre la web en una ventana propia, sin pestañas ni barra de direcciones, y utiliza el símbolo de Navaja Labs como icono.

### Plataformas

- Linux: AppImage, paquete Debian y RPM
- Windows: instalador NSIS y MSI
- macOS: DMG

La aplicación necesita conexión a internet porque el sitio se sirve desde GitHub Pages. Las actualizaciones de la web estarán disponibles sin reconstruir la aplicación.

### Compilar

Requisitos: Rust, Node.js y las dependencias nativas de Tauri para tu sistema operativo.

```sh
npm install
npx tauri icon ../assets/favicon.svg
npm run tauri build
```

## Notes

This is a web-powered desktop client, not an offline copy of the website. The site content and bilingual language selector remain maintained in the website repository.
