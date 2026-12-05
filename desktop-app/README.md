# Navaja Labs Desktop

**English** · [Español](#español)

Navaja Labs Desktop is a standalone Tauri 2 application. It opens the official Navaja Labs platform in its own native window, without browser tabs or an address bar. The bundled shell displays the live bilingual website inside a full-window webview, while the application uses the Navaja Labs icon.

## Platforms

- Linux x86_64: AppImage, DEB and RPM
- Windows x86_64: NSIS and MSI
- macOS Apple Silicon: DMG

An internet connection is required to load the live website. Website content and its ES/EN language selector are maintained centrally, so site updates appear without rebuilding the desktop app.

## Build locally

Requirements: Rust, Node.js 22+, and the native Tauri prerequisites for your operating system.

```sh
cd desktop-app
npm install
npx tauri icon ../assets/favicon.svg
npm run tauri build
```

## Release

The GitHub Actions workflow at `.github/workflows/desktop-release.yml` builds all three platform targets and creates a draft GitHub release. Run it from **Actions → Navaja Labs Desktop → Run workflow**. Review the generated assets before publishing the draft.

To prepare a new release, update the version in both `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`, then update the release tag in the workflow to match.

## Español

Navaja Labs Desktop es una aplicación independiente creada con Tauri 2. Abre la plataforma oficial de Navaja Labs en una ventana nativa, sin pestañas ni barra de direcciones. Incluye una interfaz web integrada a pantalla completa y utiliza el icono oficial de Navaja Labs.

### Plataformas

- Linux x86_64: AppImage, DEB y RPM
- Windows x86_64: instaladores NSIS y MSI
- macOS Apple Silicon: DMG

Se necesita conexión a internet para cargar el sitio web. El contenido y el selector de idioma ES/EN se mantienen en la web oficial, por lo que las actualizaciones del sitio aparecen sin reconstruir la aplicación.

### Compilar localmente

Requisitos: Rust, Node.js 22 o superior y las dependencias nativas de Tauri para tu sistema operativo.

```sh
cd desktop-app
npm install
npx tauri icon ../assets/favicon.svg
npm run tauri build
```

### Publicar una versión

El workflow `.github/workflows/desktop-release.yml` compila las tres plataformas y crea un release borrador en GitHub. Ejecútalo desde **Actions → Navaja Labs Desktop → Run workflow**. Revisa los archivos generados antes de publicar el borrador.

Para preparar una versión nueva, actualiza el número de versión en `package.json`, `src-tauri/Cargo.toml` y `src-tauri/tauri.conf.json`; después actualiza la etiqueta del release en el workflow.

## Technical note

This is a web-powered desktop client, not an offline copy of the website. The local HTML shell embeds the official site in a full-window webview and provides a bilingual connection/retry state.
