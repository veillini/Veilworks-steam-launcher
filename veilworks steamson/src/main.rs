mod steam_scan;
use eframe::egui::{self, Color32, ColorImage, RichText, TextureHandle, TextureOptions};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, process::Command};

const BG: Color32 = Color32::from_rgb(12, 15, 24);
const PANEL: Color32 = Color32::from_rgb(23, 28, 42);
const ACCENT: Color32 = Color32::from_rgb(129, 103, 245);
const TEXT: Color32 = Color32::from_rgb(232, 235, 246);

#[derive(Clone, Serialize, Deserialize)]
struct Game { name: String, command: String }
#[derive(PartialEq, Clone, Copy)]
enum Tab { Home, Library, Store }

struct Veilworks {
    background: TextureHandle,
    games: Vec<Game>,
    installed: Vec<steam_scan::InstalledGame>,
    name: String,
    command: String,
    steam_id: String,
    message: String,
    tab: Tab,
}
fn open_external(url: &str) -> std::io::Result<std::process::Child> {
    #[cfg(target_os = "windows")]
    { Command::new("rundll32.exe").arg("url.dll,FileProtocolHandler").arg(url).spawn() }
    #[cfg(target_os = "linux")]
    { Command::new("xdg-open").arg(url).spawn() }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    { Command::new("open").arg(url).spawn() }
}
fn data_path() -> PathBuf {
    let home = if cfg!(target_os = "windows") { std::env::var_os("APPDATA").or_else(|| std::env::var_os("USERPROFILE")) } else { std::env::var_os("XDG_CONFIG_HOME").or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").into_os_string())) }
        .map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    home.join("veilworks-steam").join("games.json")
}
impl Veilworks {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = PANEL;
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(38, 44, 62);
        visuals.widgets.hovered.bg_fill = ACCENT;
        visuals.selection.bg_fill = ACCENT;
        cc.egui_ctx.set_visuals(visuals);
        let img = image::load_from_memory(include_bytes!("../assets/background.jpg"))
            .expect("Nie mozna odczytac tla").to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let background = cc.egui_ctx.load_texture("hero", ColorImage::from_rgba_unmultiplied(size, img.as_raw()), TextureOptions::LINEAR);
        let games = fs::read(data_path()).ok().and_then(|x| serde_json::from_slice(&x).ok()).unwrap_or_default();
        Self { background, games, installed: steam_scan::scan(), name: String::new(), command: String::new(), steam_id: String::new(), message: "Gotowy. Oficjalny Steam obsluguje instalacje i uruchamianie.".into(), tab: Tab::Home }
    }
    fn save(&mut self) {
        let path = data_path();
        let result = path.parent().map(fs::create_dir_all).transpose()
            .and_then(|_| fs::write(&path, serde_json::to_vec_pretty(&self.games).unwrap_or_default()));
        self.message = match result { Ok(_) => "Biblioteka zapisana".into(), Err(e) => format!("Blad zapisu: {e}") };
    }
    fn open(&mut self, url: &str) {
        let result = open_external(url);
        self.message = match result {
            Ok(_) => format!("Otwieranie: {url}"), Err(e) => format!("Blad: {e}")
        };
    }
    fn steam_action(&mut self, action: &str) {
        if let Ok(id) = self.steam_id.trim().parse::<u32>() {
            let url = match action {
                "store" => format!("https://store.steampowered.com/app/{id}/"),
                "install" => format!("steam://install/{id}"),
                _ => format!("steam://rungameid/{id}"),
            };
            self.open(&url);
        } else { self.message = "Wpisz poprawny numeryczny AppID".into(); }
    }
    fn hero(&self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 205.0), egui::Sense::hover());
        let image_size = self.background.size_vec2();
        let scale = (rect.width()/image_size.x).max(rect.height()/image_size.y);
        let scaled = image_size * scale;
        let cx = ((scaled.x-rect.width())/(2.0*scaled.x)).max(0.0);
        let cy = ((scaled.y-rect.height())/(2.0*scaled.y)).max(0.0);
        ui.painter().image(self.background.id(), rect, egui::Rect::from_min_max(egui::pos2(cx,cy), egui::pos2(1.0-cx,1.0-cy)), Color32::WHITE);
        ui.painter().rect_filled(rect, 12.0, Color32::from_black_alpha(125));
        ui.painter().text(rect.left_top()+egui::vec2(24.0, 32.0), egui::Align2::LEFT_TOP, "YOUR GAMES. YOUR RULES.", egui::FontId::proportional(26.0), Color32::WHITE);
        ui.painter().text(rect.left_top()+egui::vec2(24.0, 77.0), egui::Align2::LEFT_TOP, "VEILWORKS  /  DESKTOP EDITION", egui::FontId::proportional(14.0), Color32::from_rgb(211,200,255));
        ui.painter().text(rect.left_bottom()+egui::vec2(24.0,-30.0), egui::Align2::LEFT_BOTTOM, "lubie femboyow", egui::FontId::proportional(16.0), Color32::WHITE);
    }
    fn library(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Twoja biblioteka").color(TEXT));
        ui.horizontal(|ui| {
            ui.label(format!("Wykryte gry Steam: {}", self.installed.len()));
            if ui.button("Odswiez biblioteke Steam").clicked() {
                self.installed = steam_scan::scan();
                self.message = format!("Znaleziono {} zainstalowanych gier Steam", self.installed.len());
            }
        });
        ui.add_space(8.0);
        egui::Frame::new().fill(PANEL).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
            ui.label(RichText::new("Zainstalowane gry Steam").strong().color(ACCENT));
            if self.installed.is_empty() { ui.label("Nie znaleziono gier. Sprawdz instalacje Steam lub VEILWORKS_STEAM_PATH."); }
            egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                for game in &self.installed {
                    let appid = game.appid;
                    let name = game.name.clone();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&name).color(TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("▶ Graj").clicked() {
                                self.message = match open_external(&format!("steam://rungameid/{appid}")) {
                                    Ok(_) => format!("Uruchamianie: {name}"), Err(e) => format!("Blad: {e}")
                                };
                            }
                        });
                    });
                    ui.separator();
                }
            });
        });
        ui.add_space(14.0);
        ui.label(RichText::new("Wlasne skroty").strong().color(TEXT));
        ui.label("Dodaj skrot do gry lub instalatora z dysku.");
        egui::Frame::new().fill(PANEL).corner_radius(12.0).inner_margin(14.0).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Nazwa"); ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(190.0).hint_text("Moja gra"));
                ui.label("Sciezka / polecenie"); ui.add(egui::TextEdit::singleline(&mut self.command).desired_width(290.0).hint_text("Sciezka lub polecenie startowe"));
                if ui.button("+ Dodaj").clicked() {
                    if self.name.trim().is_empty() || self.command.trim().is_empty() { self.message = "Wpisz nazwe i sciezke".into(); }
                    else { self.games.push(Game { name: self.name.trim().into(), command: self.command.trim().into() }); self.name.clear(); self.command.clear(); self.save(); }
                }
            });
        });
        ui.add_space(12.0);
        let mut remove = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (i, game) in self.games.iter().enumerate() {
                egui::Frame::new().fill(PANEL).corner_radius(9.0).inner_margin(12.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("◆").color(ACCENT).size(22.0));
                        ui.label(RichText::new(&game.name).color(TEXT).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Usun").clicked() { remove = Some(i); }
                            if ui.button("▶ Graj").clicked() {
                                #[cfg(target_os = "windows")]
                                let result = Command::new("cmd").arg("/C").arg(&game.command).spawn();
                                #[cfg(not(target_os = "windows"))]
                                let result = Command::new("sh").arg("-c").arg(&game.command).spawn();
                                self.message = match result {
                                    Ok(_) => format!("Uruchomiono: {}", game.name), Err(e) => format!("Blad: {e}")
                                };
                            }
                        });
                    });
                });
                ui.add_space(7.0);
            }
        });
        if let Some(i) = remove { self.games.remove(i); self.save(); }
    }
    fn store(&mut self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Steam Store").color(TEXT));
        ui.label("Przegladaj sklep i zarzadzaj grami przez oficjalny klient Steam.");
        ui.add_space(10.0);
        egui::Frame::new().fill(PANEL).corner_radius(12.0).inner_margin(18.0).show(ui, |ui| {
            if ui.button("🛒 Otworz Steam Store").clicked() { self.open("https://store.steampowered.com/?l=polish"); }
            ui.add_space(14.0);
            ui.horizontal(|ui| { ui.label("Steam AppID:"); ui.add(egui::TextEdit::singleline(&mut self.steam_id).desired_width(140.0).hint_text("np. 570")); });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Strona gry").clicked() { self.steam_action("store"); }
                if ui.button("⬇ Instaluj").clicked() { self.steam_action("install"); }
                if ui.button("▶ Uruchom").clicked() { self.steam_action("play"); }
            });
            ui.label(RichText::new("Wymaga zainstalowanego i zalogowanego Steam.").small().color(Color32::GRAY));
        });
    }
}
impl eframe::App for Veilworks {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::SidePanel::left("sidebar").exact_width(195.0).frame(egui::Frame::new().fill(Color32::from_rgb(17,20,32)).inner_margin(14.0)).show(ctx, |ui| {
            ui.add_space(20.0);
            ui.label(RichText::new("◈ VEILWORKS").size(23.0).strong().color(ACCENT));
            ui.label(RichText::new("STEAM  /  BETA").small().color(Color32::GRAY));
            ui.add_space(32.0);
            for (tab, label) in [(Tab::Home,"⌂  Glowna"),(Tab::Library,"▦  Biblioteka"),(Tab::Store,"◈  Sklep")] {
                if ui.add_sized([ui.available_width(),38.0], egui::Button::new(RichText::new(label).color(if self.tab==tab { Color32::WHITE } else { TEXT })).fill(if self.tab==tab { ACCENT } else { PANEL })).clicked() { self.tab=tab; }
                ui.add_space(8.0);
            }
            ui.add_space(22.0);
            if ui.button("Otworz Steam ↗").clicked() { self.open("steam://open/main"); }
            if ui.button("Znajomi ↗").clicked() { self.open("steam://friends/"); }
        });
        egui::TopBottomPanel::bottom("status").frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(16, 9))).show(ctx, |ui| {
            ui.label(RichText::new(format!("●  {}", self.message)).color(Color32::from_rgb(177, 215, 188)).small());
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(22))).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.tab {
                    Tab::Home => {
                        ui.label(RichText::new("Witaj w Veilworks Steam").size(25.0).strong().color(TEXT));
                        ui.add_space(13.0);
                        self.hero(ui);
                        ui.add_space(20.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("🎮  Moje gry").clicked() { self.tab=Tab::Library; }
                            if ui.button("🛒  Przejdz do sklepu").clicked() { self.tab=Tab::Store; }
                            if ui.button("▶  Steam").clicked() { self.open("steam://open/main"); }
                        });
                        ui.add_space(14.0);
                        ui.label(RichText::new(format!("Wykryto {} gier Steam + {} wlasnych skrotow",self.installed.len(),self.games.len())).color(TEXT));
                    }
                    Tab::Library => self.library(ui),
                    Tab::Store => self.store(ui),
                }
            });
        });
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("Veilworks Steam").with_inner_size([1100.0, 720.0]).with_min_inner_size([700.0, 500.0]), ..Default::default() };
    eframe::run_native("Veilworks Steam", options, Box::new(|cc| Ok(Box::new(Veilworks::new(cc)))))
}
