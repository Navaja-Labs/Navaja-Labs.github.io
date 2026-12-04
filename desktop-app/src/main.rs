use iced::{executor, widget::{button, column, container, row, scrollable, svg, text, Space}, widget::svg::Handle, Alignment, Application, Command, Element, Length, Settings, Theme};
fn main() -> iced::Result {
    NavajaDesktop::run(Settings { window: iced::window::Settings { size: (1180, 760), min_size: Some((860, 560)), ..Default::default() }, ..Settings::default() })
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page { Home, Projects, Releases, Docs, Community }
#[derive(Debug, Clone, Copy)]
enum Message { Navigate(Page), ToggleLanguage }
struct NavajaDesktop { page: Page, english: bool }
impl Application for NavajaDesktop {
    type Executor = executor::Default; type Message = Message; type Theme = Theme; type Flags = ();
    fn new(_: ()) -> (Self, Command<Message>) { (Self { page: Page::Home, english: false }, Command::none()) }
    fn title(&self) -> String { String::from("Navaja Labs") }
    fn theme(&self) -> Theme { Theme::Dark }
    fn update(&mut self, message: Message) -> Command<Message> {
        match message { Message::Navigate(p) => self.page = p, Message::ToggleLanguage => self.english = !self.english }
        Command::none()
    }
    fn view(&self) -> Element<'_, Message> {
        let es = !self.english;
        let nav = |page, label: &'static str, selected| {
            let label = if selected { format!("▸  {label}") } else { format!("   {label}") };
            button(text(label).size(15)).width(Length::Fill).padding([12, 14]).on_press(Message::Navigate(page))
        };
        let sidebar = container(column![
            row![svg(Handle::from_memory(include_bytes!("../assets/navaja-mark.svg").as_slice())).width(Length::Fixed(42.0)).height(Length::Fixed(42.0)), column![text("NAVAJA LABS").size(17), text("BUILD BOLDLY. SHIP OPENLY.").size(9)].spacing(2)].spacing(8).align_items(Alignment::Center),
            Space::with_height(Length::Fixed(28.0)),
            nav(Page::Home, if es { "Inicio" } else { "Home" }, self.page == Page::Home),
            nav(Page::Projects, if es { "Proyectos" } else { "Projects" }, self.page == Page::Projects),
            nav(Page::Releases, "Releases", self.page == Page::Releases),
            nav(Page::Docs, if es { "Documentación" } else { "Documentation" }, self.page == Page::Docs),
            nav(Page::Community, if es { "Comunidad" } else { "Community" }, self.page == Page::Community),
            Space::with_height(Length::Fill),
            button(text(if es { "EN  ·  English" } else { "ES  ·  Español" }).size(13)).width(Length::Fill).padding(12).on_press(Message::ToggleLanguage),
            text("Navaja Labs Desktop  ·  0.2.0").size(10),
        ].spacing(7).padding(18).height(Length::Fill)).width(Length::Fixed(245.0));
        let heading = match self.page {
            Page::Home => if es { "Construye sin límites." } else { "Build without limits." },
            Page::Projects => if es { "Nuestros proyectos" } else { "Our projects" },
            Page::Releases => "Releases",
            Page::Docs => if es { "Documentación" } else { "Documentation" },
            Page::Community => if es { "Comunidad" } else { "Community" },
        };
        let subtitle = match self.page {
            Page::Home => if es { "Un espacio para explorar el ecosistema Navaja Labs." } else { "A place to explore the Navaja Labs ecosystem." },
            Page::Projects => if es { "Software abierto creado por Navaja Labs." } else { "Open software built by Navaja Labs." },
            Page::Releases => if es { "Versiones y publicaciones de nuestros proyectos." } else { "Versions and releases from our projects." },
            Page::Docs => if es { "Guías, referencias y recursos para desarrolladores." } else { "Guides, references and developer resources." },
            Page::Community => if es { "Comparte ideas y participa en la comunidad." } else { "Share ideas and take part in the community." },
        };
        let content = column![text(heading).size(34), text(subtitle).size(15), Space::with_height(Length::Fixed(20.0)), self.page_content(es)].spacing(12).padding(34).width(Length::Fill);
        row![sidebar, scrollable(content).height(Length::Fill)].into()
    }
}
impl NavajaDesktop {
    fn page_content(&self, es: bool) -> Element<'_, Message> {
        let card = |name: &'static str, description: &'static str| container(column![text(name).size(19), text(description).size(13)].spacing(9)).padding(20).width(Length::Fill);
        let projects = if es {
            vec![("Linux Optimizer", "Herramientas de optimización para distribuciones Linux."), ("Navaja Task Manager", "Administrador de procesos ligero, construido con Rust."), ("Malbolge Studio", "Un entorno de desarrollo para el lenguaje esotérico Malbolge."), ("Luau Runtime", "Runtime y herramientas experimentales para Luau."), ("FR-OS", "Proyecto de sistema operativo de la comunidad.")]
        } else {
            vec![("Linux Optimizer", "Optimization tools for Linux distributions."), ("Navaja Task Manager", "A lightweight process manager built with Rust."), ("Malbolge Studio", "A development environment for the esoteric Malbolge language."), ("Luau Runtime", "Experimental runtime and tools for Luau."), ("FR-OS", "A community operating system project.")]
        };
        let mut items = column![];
        match self.page {
            Page::Home => {
                items = items.push(card("Navaja Labs", "Build boldly. Ship openly."));
                items = items.push(text(if es { "Explora el ecosistema" } else { "Explore the ecosystem" }).size(23));
                for (name, desc) in projects.iter().take(3) { items = items.push(card(name, desc)); }
                items = items.push(text(if es { "Usa el menú para explorar todas las secciones." } else { "Use the sidebar to explore every section." }).size(13));
            }
            Page::Projects => for (name, desc) in &projects { items = items.push(card(name, desc)); },
            Page::Releases => {
                items = items.push(card("GitHub Releases", if es { "Consulta las versiones publicadas en los repositorios de Navaja Labs." } else { "Browse published versions across Navaja Labs repositories." }));
                items = items.push(text("github.com/orgs/Navaja-Labs/repositories").size(13));
            }
            Page::Docs => items = items.push(card(if es { "Documentación de proyectos" } else { "Project documentation" }, if es { "Cada repositorio mantiene sus propias instrucciones, guías y referencias." } else { "Each repository maintains its own setup instructions, guides and references." })),
            Page::Community => items = items.push(card("Discussions", if es { "Preguntas, ideas, muestras y colaboraciones de la comunidad." } else { "Questions, ideas, showcases and community collaboration." })),
        }
        container(items.spacing(14).width(Length::Fill)).width(Length::Fill).into()
    }
}