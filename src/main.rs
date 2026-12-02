mod impact;
mod libs;

use eframe::egui;
use impact::ImpactGame;
use libs::gtk4;
use libs::Gtk4Config;

/// Telas da aplicação
enum Tela {
    Menu,
    Jogo(ImpactGame),
}

/// Aplicação principal Arcade Games
struct ArcadeApp {
    tela: Tela,
}

impl Default for ArcadeApp {
    fn default() -> Self {
        Self {
            tela: Tela::Menu,
        }
    }
}

impl eframe::App for ArcadeApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        match &mut self.tela {
            Tela::Menu => {
                desenhar_menu(ctx, frame, &mut self.tela);
            }
            Tela::Jogo(jogo) => {
                jogo.update(ctx, frame);
                if jogo.terminou() {
                    self.tela = Tela::Menu;
                }
            }
        }
    }
}

/// Ponto de entrada da aplicação
fn main() -> eframe::Result<()> {
    let cfg = Gtk4Config::load_freebsd_xfce().with_accent(libs::AdwAccent::Blue);
    eframe::run_native(
        "Arcade Games",
        cfg.native_options("org.olen1962.arcadegames", [980.0, 660.0]),
        Box::new(|cc| {
            cfg.apply(cc);
            Ok(Box::new(ArcadeApp::default()))
        }),
    )
}

/// Ecrã inicial com estilo Adwaita / GTK4
fn desenhar_menu(ctx: &egui::Context, frame: &mut eframe::Frame, tela: &mut Tela) {
    gtk4::adw_application_window(ctx, |ui| {
        // Header bar com título centrado e botão sair à direita
        gtk4::adw_header_bar(
            ui,
            "Arcade Games",
            Some("Impact! • Breakout estilo ZX Spectrum 1988"),
            |_ui| {
                // lado esquerdo vazio
            },
            |ui| {
                if gtk4::gtk_button_destructive(ui, "Sair").clicked() {
                    frame.close();
                }
            },
        );

        ui.add_space(24.0);

        // Conteúdo centrado com clamp
        gtk4::adw_clamp(ui, 520.0, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new("Impact!")
                        .heading()
                        .strong()
                        .size(32.0),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Ação arcade estilo Breakout")
                        .size(16.0)
                        .color(egui::Color32::from_rgb(0x9A, 0x99, 0x9E)),
                );
                ui.add_space(24.0);

                if gtk4::gtk_button_suggested(ui, "Jogar Impact!").clicked() {
                    *tela = Tela::Jogo(ImpactGame::novo());
                }
                ui.add_space(12.0);
                if gtk4::gtk_button_flat(ui, "Editor de níveis").clicked() {
                    // Placeholder futuro
                    gtk4::adw_toast(ctx, "Editor de níveis ainda não implementado");
                }
            });

            ui.add_space(16.0);

            gtk4::adw_banner(
                ui,
                "Controlo: setas esquerda/direita movem a raquete; espaço lança a bola",
                None,
            );
        });
    });
}
