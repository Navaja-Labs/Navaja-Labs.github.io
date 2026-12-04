use directories::ProjectDirs;
use iced::{
    executor,
    widget::{button, column, container, row, scrollable, svg, text, text_input, Space},
    widget::svg::Handle,
    Alignment, Application, Command, Element, Length, Settings, Theme,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

fn main() -> iced::Result {
    NavajaDesktop::run(Settings {
        window: iced::window::Settings {
            size: (1180, 760),
            min_size: Some((860, 560)),
            ..Default::default()
        },
        ..Settings::default()
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page { Home, Projects, Releases, Docs, Community }

#[derive(Debug, Clone)]
enum Message {
    Navigate(Page),
    ToggleLanguage,
    SearchChanged(String),
    SelectProject(usize),
    ClearSelection,
    OpenUrl(&'static str),
    Ignore,
}

#[derive(Debug, Clone, Copy)]
struct Project {
    name: &'static str,
    description_es: &'static str,
    description_en: &'static str,
    repo: &'static str,
    status_es: &'static str,
    status_en: &'static str,
}

const PROJECTS: &[Project] = &[
    Project { name: "Linux Optimizer", description_es: "Herramientas de optimización para distribuciones Linux, con enfoque en rendimiento, control y configuración.", description_en: "Linux distribution optimization tools focused on performance, control and configuration.", repo: "https://github.com/Navaja-Labs/Linux-Optimizer", status_es: "En desarrollo", status_en: "In development" },
    Project { name: "Navaja Task Manager", description_es: "Administrador de procesos nativo construido con Rust e Iced.", description_en: "Native process manager built with Rust and Iced.", repo: "https://github.com/Navaja-Labs/TaskManager", status_es: "En desarrollo", status_en: "In development" },
    Project { name: "Malbolge Studio", description_es: "Entorno de trabajo para explorar, escribir y ejecutar el lenguaje esotérico Malbolge.", description_en: "A workbench for exploring, writing and running the esoteric Malbolge language.", repo: "https://github.com/Navaja-Labs/Malbolge-Studio", status_es: "En desarrollo", status_en: "In development" },
    Project { name: "Luau Runtime", description_es: "Runtime experimental y herramientas para ejecutar y probar código Luau.", description_en: "Experimental runtime and tools for running and testing Luau code.", repo: "https://github.com/Navaja-Labs/Luau-Runtime", status_es: "En desarrollo", status_en: "In development" },
    Project { name: "FR-OS", description_es: "Proyecto comunitario de sistema operativo y experimentación de software.", description_en: "Community operating system and software experimentation project.", repo: "https://github.com/Navaja-Labs/FR-OS", status_es: "Proyecto comunitario", status_en: "Community project" },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppConfig {
    english: bool,
}
impl Default for AppConfig {
    fn default() -> Self { Self { english: false } }
}

struct NavajaDesktop {
    page: Page,
    config: AppConfig,
    query: String,
    selected_project: Option<usize>,
    config_path: Option<PathBuf>,
}

impl Application for NavajaDesktop {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_: ()) -> (Self, Command<Message>) {
        let config_path = config_path();
        let config = config_path.as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|raw| serde_json::from_str::<AppConfig>(&raw).ok())
            .unwrap_or_default();
        (Self { page: Page::Home, config, query: String::new(), selected_project: None, config_path }, Command::none())
    }

    fn title(&self) -> String { "Navaja Labs".into() }
    fn theme(&self) -> Theme { Theme::Dark }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::Navigate(page) => {
                self.page = page;
                self.selected_project = None;
                self.query.clear();
            }
            Message::ToggleLanguage => {
                self.config.english = !self.config.english;
                self.persist_config();
            }
            Message::SearchChanged(query) => self.query = query,
            Message::SelectProject(index) => self.selected_project = Some(index),
            Message::ClearSelection => self.selected_project = None,
            Message::OpenUrl(url) => { let _ = open::that(url); }
            Message::Ignore => {}
        }
        Command::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let en = self.config.english;
        let nav = |page, label: &'static str, selected| {
            let label = if selected { format!("▸  {label}") } else { format!("   {label}") };
            button(text(label).size(15)).width(Length::Fill).padding([12, 14]).on_press(Message::Navigate(page))
        };
        let brand = row![
            svg(Handle::from_memory(include_bytes!("../assets/navaja-mark.svg").as_slice()))
                .width(Length::Fixed(42.0)).height(Length::Fixed(42.0)),
            column![text("NAVAJA LABS").size(17), text("BUILD BOLDLY. SHIP OPENLY.").size(9)].spacing(2)
        ].spacing(8).align_items(Alignment::Center);
        let sidebar = container(column![
            brand,
            Space::with_height(Length::Fixed(28.0)),
            nav(Page::Home, if en { "Home" } else { "Inicio" }, self.page == Page::Home),
            nav(Page::Projects, if en { "Projects" } else { "Proyectos" }, self.page == Page::Projects),
            nav(Page::Releases, "Releases", self.page == Page::Releases),
            nav(Page::Docs, if en { "Documentation" } else { "Documentación" }, self.page == Page::Docs),
            nav(Page::Community, if en { "Community" } else { "Comunidad" }, self.page == Page::Community),
            Space::with_height(Length::Fill),
            text(if en { "LOCAL MODE · OFFLINE READY" } else { "MODO LOCAL · LISTO SIN INTERNET" }).size(9),
            button(text(if en { "ES  ·  Español" } else { "EN  ·  English" }).size(13))
                .width(Length::Fill).padding(12).on_press(Message::ToggleLanguage),
            text("Navaja Labs Desktop  ·  0.3.0").size(10),
        ].spacing(7).padding(18).height(Length::Fill)).width(Length::Fixed(245.0));

        let (heading, subtitle) = self.page_copy(en);
        let content = column![
            text(heading).size(34),
            text(subtitle).size(15),
            Space::with_height(Length::Fixed(16.0)),
            self.page_content(en),
        ].spacing(12).padding(34).width(Length::Fill);
        row![sidebar, scrollable(content).height(Length::Fill)].into()
    }
}

impl NavajaDesktop {
    fn page_copy(&self, en: bool) -> (&'static str, &'static str) {
        match self.page {
            Page::Home => if en { ("Build without limits.", "A native workspace for the Navaja Labs ecosystem.") } else { ("Construye sin límites.", "Un espacio nativo para explorar el ecosistema Navaja Labs.") },
            Page::Projects => if en { ("Our projects", "Browse the locally bundled project catalog.") } else { ("Nuestros proyectos", "Explora el catálogo de proyectos incluido en la aplicación.") },
            Page::Releases => if en { ("Releases", "Release information is opened externally when you choose.") } else { ("Versiones", "La información de releases se consulta externamente solo cuando tú lo decides.") },
            Page::Docs => if en { ("Documentation", "A small offline guide to using and contributing to Navaja Labs.") } else { ("Documentación", "Una guía local para usar y contribuir a Navaja Labs.") },
            Page::Community => if en { ("Community", "Community links are optional; this page remains available offline.") } else { ("Comunidad", "Los enlaces comunitarios son opcionales; esta sección funciona sin conexión.") },
        }
    }

    fn page_content(&self, en: bool) -> Element<'_, Message> {
        let card = |title: String, body: String| {
            container(column![text(title).size(19), text(body).size(13)].spacing(9))
                .padding(20).width(Length::Fill)
        };
        let mut items = column![].spacing(14).width(Length::Fill);
        match self.page {
            Page::Home => {
                items = items.push(card(
                    if en { "Independent desktop application".into() } else { "Aplicación de escritorio independiente".into() },
                    if en { "The interface, project catalog, navigation and guide are bundled locally. No website, browser engine or network connection is required to start or use these sections.".into() }
                    else { "La interfaz, el catálogo de proyectos, la navegación y la guía vienen incluidos localmente. No se necesita el sitio web, un motor de navegador ni conexión para iniciar o usar estas secciones.".into() }
                ));
                items = items.push(text(if en { "Featured projects" } else { "Proyectos destacados" }).size(23));
                for (index, project) in PROJECTS.iter().take(3).enumerate() {
                    items = items.push(self.project_card(index, project, en));
                }
                items = items.push(card(
                    if en { "Offline by design".into() } else { "Diseñada para funcionar sin conexión".into() },
                    if en { "Your language preference is saved on this device. External links open in your system browser only after you press a link.".into() }
                    else { "Tu idioma preferido se guarda en este dispositivo. Los enlaces externos solo se abren en el navegador del sistema cuando presionas uno.".into() }
                ));
            }
            Page::Projects => {
                items = items.push(text_input(if en { "Search projects..." } else { "Buscar proyectos..." }, &self.query)
                    .on_input(Message::SearchChanged).padding(12).width(Length::Fill));
                let query = self.query.to_lowercase();
                let matches: Vec<(usize, &Project)> = PROJECTS.iter().enumerate()
                    .filter(|(_, p)| query.is_empty() || p.name.to_lowercase().contains(&query)
                        || p.description_es.to_lowercase().contains(&query)
                        || p.description_en.to_lowercase().contains(&query))
                    .collect();
                if matches.is_empty() {
                    items = items.push(card(
                        if en { "No projects found".into() } else { "No se encontraron proyectos".into() },
                        if en { "Try another search term.".into() } else { "Prueba con otro término de búsqueda.".into() }
                    ));
                }
                for (index, project) in matches {
                    items = items.push(self.project_card(index, project, en));
                }
                if let Some(index) = self.selected_project {
                    if let Some(project) = PROJECTS.get(index) {
                        items = items.push(card(
                            if en { format!("Selected: {}", project.name) } else { format!("Seleccionado: {}", project.name) },
                            if en { project.description_en.into() } else { project.description_es.into() }
                        ));
                        items = items.push(button(text(if en { "Open repository in browser" } else { "Abrir repositorio en el navegador" }))
                            .padding(12).on_press(Message::OpenUrl(project.repo)));
                    }
                }
            }
            Page::Releases => {
                items = items.push(card(
                    if en { "No live data is loaded".into() } else { "No se carga información en vivo".into() },
                    if en { "This app does not silently contact GitHub. Open the organization releases page to check published versions; the rest of the app keeps working offline.".into() }
                    else { "Esta aplicación no contacta GitHub en segundo plano. Abre la página de releases de la organización para consultar versiones publicadas; el resto de la aplicación seguirá funcionando sin internet.".into() }
                ));
                items = items.push(button(text(if en { "Open Navaja Labs releases" } else { "Abrir releases de Navaja Labs" }))
                    .padding(12).on_press(Message::OpenUrl("https://github.com/orgs/Navaja-Labs/repositories?type=all")));
                for project in PROJECTS {
                    items = items.push(card(project.name.into(), if en { project.status_en.into() } else { project.status_es.into() }));
                }
            }
            Page::Docs => {
                let guides = if en {
                    [("Run locally", "Install stable Rust, enter desktop-app and run cargo run. The application does not need a web server."),
                     ("Build a release", "Run cargo test and cargo build --release from desktop-app. The executable is generated in target/release."),
                     ("Contribute", "Open an issue describing the problem or proposal, then submit a focused pull request with tests and documentation."),
                     ("Privacy and offline use", "The catalog and this guide are local. The app stores only its language preference in the operating system configuration directory.")]
                } else {
                    [("Ejecutar localmente", "Instala Rust estable, entra en desktop-app y ejecuta cargo run. La aplicación no necesita un servidor web."),
                     ("Compilar una versión", "Ejecuta cargo test y cargo build --release desde desktop-app. El ejecutable se genera en target/release."),
                     ("Contribuir", "Abre un issue que describa el problema o propuesta y después envía un pull request enfocado, con pruebas y documentación."),
                     ("Privacidad y modo offline", "El catálogo y esta guía son locales. La app solo guarda la preferencia de idioma en el directorio de configuración del sistema operativo.")]
                };
                for (title, body) in guides { items = items.push(card(title.into(), body.into())); }
                items = items.push(button(text(if en { "Open contribution guide" } else { "Abrir guía de contribución" }))
                    .padding(12).on_press(Message::OpenUrl("https://github.com/Navaja-Labs/Navaja-Labs.github.io")));
            }
            Page::Community => {
                items = items.push(card(
                    if en { "Available offline".into() } else { "Disponible sin conexión".into() },
                    if en { "You can read this information without an account or network connection. Online participation is an explicit external action.".into() }
                    else { "Puedes consultar esta información sin cuenta ni conexión. Participar en línea es una acción externa explícita.".into() }
                ));
                items = items.push(button(text(if en { "Open community discussions" } else { "Abrir discusiones de la comunidad" }))
                    .padding(12).on_press(Message::OpenUrl("https://github.com/Navaja-Labs/Navaja-Labs.github.io/discussions")));
            }
        }
        container(items).width(Length::Fill).into()
    }

    fn project_card(&self, index: usize, project: &Project, en: bool) -> Element<'_, Message> {
        let description = if en { project.description_en } else { project.description_es };
        let status = if en { project.status_en } else { project.status_es };
        container(row![
            column![text(project.name).size(18), text(description).size(13), text(status).size(11)].spacing(7).width(Length::Fill),
            button(text(if en { "Details" } else { "Detalles" })).padding(10).on_press(Message::SelectProject(index)),
        ].align_items(Alignment::Center).spacing(12))
            .padding(18).width(Length::Fill).into()
    }

    fn persist_config(&self) {
        if let Some(path) = &self.config_path {
            if let Some(parent) = path.parent() { let _ = fs::create_dir_all(parent); }
            if let Ok(json) = serde_json::to_string_pretty(&self.config) {
                let _ = fs::write(path, json);
            }
        }
    }
}

fn config_path() -> Option<PathBuf> {
    ProjectDirs::from("org", "NavajaLabs", "NavajaLabsDesktop")
        .map(|dirs| dirs.config_dir().join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_expected_projects() {
        assert!(PROJECTS.len() >= 5);
        assert!(PROJECTS.iter().any(|p| p.name == "Linux Optimizer"));
        assert!(PROJECTS.iter().any(|p| p.name == "Malbolge Studio"));
    }

    #[test]
    fn every_project_has_description_and_repository() {
        for project in PROJECTS {
            assert!(!project.description_es.is_empty());
            assert!(!project.description_en.is_empty());
            assert!(project.repo.starts_with("https://github.com/Navaja-Labs/"));
        }
    }

    #[test]
    fn language_defaults_to_spanish() {
        assert!(!AppConfig::default().english);
    }

    #[test]
    fn configuration_round_trips() {
        let config = AppConfig { english: true };
        let encoded = serde_json::to_string(&config).unwrap();
        let decoded: AppConfig = serde_json::from_str(&encoded).unwrap();
        assert!(decoded.english);
    }
}
