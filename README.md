# Navaja Labs — Official Website

Official multi-page website for [Navaja Labs](https://github.com/Navaja-Labs), published with GitHub Pages.

## Pages

- [Home](https://navaja-labs.github.io/home/)
- [Projects](https://navaja-labs.github.io/projects/)
- [Releases](https://navaja-labs.github.io/releases/)
- [Documentation](https://navaja-labs.github.io/documentation/)
- [Developers](https://navaja-labs.github.io/developers/)
- [Community](https://navaja-labs.github.io/community/)
- [About](https://navaja-labs.github.io/about/)

## Implementation

Static HTML, CSS, and vanilla JavaScript. No build step is required.

The interface adapts to screen size and touch capability, provides a mobile navigation menu, uses subtle reveal and pointer effects on supported desktop devices, and respects reduced-motion and data-saving preferences.


## Desktop application

A standalone Tauri desktop client is available in [desktop-app/](desktop-app/). It opens the live bilingual website in its own window and uses the Navaja Labs logo as the application icon. Release builds target Linux, Windows, and macOS; see the [desktop release workflow](.github/workflows/desktop-release.yml).

## Aplicación de escritorio

Hay un cliente de escritorio independiente basado en Tauri en [desktop-app/](desktop-app/). Abre el sitio bilingüe en su propia ventana y utiliza el logo de Navaja Labs como icono. Las compilaciones de lanzamiento contemplan Linux, Windows y macOS.

## Enable GitHub Pages

In this repository, open **Settings → Pages**. Under **Build and deployment**, choose **Deploy from a branch**, select branch **main** and folder **/(root)**, then save.

Once deployment finishes, the site will be available at https://navaja-labs.github.io/.

## License

Website source code: MIT. Individual Navaja Labs projects retain their own licenses.
