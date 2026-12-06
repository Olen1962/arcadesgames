mod audio;
mod ball;
mod bricks;
mod constants;
mod impact;
mod impact_audio;
mod inimigos;
mod libs;
mod paddle;
mod powerups;
mod space_invaders;

use eframe::egui;
use impact::ImpactGame;
use libs::{widgets, VisualConfig};
use space_invaders::SpaceInvaders;
use constants::{Cores, TipoPowerUp};

enum Tela {
    Menu,
    Jogo(ImpactGame),
    SpaceInvaders(SpaceInvaders),
}

struct ArcadeApp {
    tela: Tela,
    sair: bool,
    cores: Cores,
    powerups_ativos: [bool; 9],
}

impl Default for ArcadeApp {
    fn default() -> Self {
        Self {
            tela: Tela::Menu,
            sair: false,
            cores: Cores::neon(),
            powerups_ativos: [true; 9],
        }
    }
}

impl eframe::App for ArcadeApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.sair {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        let input = ctx.input(|i| i.clone());
        if matches!(&self.tela, Tela::Menu)
            && (input.key_pressed(egui::Key::Escape) || input.key_pressed(egui::Key::Q))
        {
            self.sair = true;
            return;
        }

        let mut voltar_menu = false;
        let mut jogar_novamente = false;

        if matches!(&self.tela, Tela::Menu) {
            desenhar_menu(ctx, &mut self.tela, &mut self.sair, &mut self.powerups_ativos);
        } else {
            match &mut self.tela {
                Tela::Jogo(jogo) => {
                    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                        jogo.update(ctx, frame);
                        jogo.desenhar(ui, &self.cores);
                    });
                    if jogo.sair_para_menu {
                        voltar_menu = true;
                    } else if jogo.terminou && input.key_pressed(egui::Key::J) {
                        jogar_novamente = true;
                    }
                }
                Tela::SpaceInvaders(jogo) => {
                    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                        jogo.update(ctx);
                        jogo.desenhar(ui);
                    });
                    if jogo.sair_para_menu {
                        voltar_menu = true;
                    }
                }
                Tela::Menu => {}
            }
        }

        if jogar_novamente {
            let selecionados = powerups_selecionados(&self.powerups_ativos);
            self.tela = Tela::Jogo(ImpactGame::novo(selecionados));
        } else if voltar_menu {
            self.tela = Tela::Menu;
        }
    }
}

fn main() -> eframe::Result<()> {
    let cfg = VisualConfig::load_freebsd_xfce().with_accent(libs::AdwAccent::Blue);
    eframe::run_native(
        "Arcade Games",
        cfg.native_options("org.olen1962.arcadegames", [980.0, 660.0]),
        Box::new(|cc| {
            cfg.apply(cc);
            Ok(Box::new(ArcadeApp::default()))
        }),
    )
}

fn powerups_selecionados(ativos: &[bool; 9]) -> Vec<TipoPowerUp> {
    [
        TipoPowerUp::VelocidadeLenta,
        TipoPowerUp::Ima,
        TipoPowerUp::Multibola,
        TipoPowerUp::RaqueteLarga,
        TipoPowerUp::Torch,
        TipoPowerUp::Laser,
        TipoPowerUp::SmartBomb,
        TipoPowerUp::Missile,
        TipoPowerUp::ForceField,
    ]
    .into_iter()
    .zip(ativos.iter())
    .filter_map(|(tipo, ativo)| if *ativo { Some(tipo) } else { None })
    .collect()
}

fn desenhar_menu(
    ctx: &egui::Context,
    tela: &mut Tela,
    sair: &mut bool,
    powerups_ativos: &mut [bool; 9],
) {
    widgets::adw_application_window(ctx, |ui| {
        widgets::adw_header_bar(
            ui,
            "ARCADE GAMES",
            Some("Clássicos arcade • Rust + egui"),
            |_ui| {},
            |ui| {
                if widgets::gtk_button_destructive(ui, "Sair").clicked() {
                    *sair = true;
                }
            },
        );

        widgets::adw_clamp(ui, 900.0, |ui| {
            ui.add_space(22.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("INSERT COIN")
                        .monospace()
                        .size(13.0)
                        .strong()
                        .color(egui::Color32::from_rgb(90, 220, 180)),
                );
                ui.add_space(5.0);
                ui.label(
                    egui::RichText::new("Escolhe o teu jogo")
                        .size(29.0)
                        .strong(),
                );
                ui.label(
                    egui::RichText::new("Dois clássicos, uma só máquina.")
                        .size(14.0)
                        .color(egui::Color32::from_rgb(155, 160, 175)),
                );
            });
            ui.add_space(22.0);

            ui.horizontal_top(|ui| {
                ui.add_space(8.0);
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(27, 31, 43))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 75, 100)))
                    .corner_radius(egui::CornerRadius::same(16))
                    .inner_margin(egui::Margin::same(18))
                    .show(ui, |ui| {
                        ui.set_width(385.0);
                        ui.set_min_height(360.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("▰  IMPACT!").monospace().size(23.0).strong().color(egui::Color32::from_rgb(90, 220, 255)));
                            ui.add_space(5.0);
                            ui.label(egui::RichText::new("Breakout • ZX Spectrum • 1988").size(13.0).color(egui::Color32::GRAY));
                            ui.add_space(14.0);
                            ui.label(egui::RichText::new("Destrói os tijolos, recolhe tokens e desbloqueia poderes.").size(14.0));
                            ui.add_space(14.0);
                            if widgets::gtk_button_suggested(ui, "Jogar Impact!").clicked() {
                                *tela = Tela::Jogo(ImpactGame::novo(powerups_selecionados(powerups_ativos)));
                            }
                            ui.add_space(13.0);
                            ui.label(egui::RichText::new("POWER-UPS").strong().size(12.0).color(egui::Color32::from_rgb(180, 190, 210)));
                            ui.horizontal(|ui| {
                                if widgets::gtk_button_flat(ui, "Todos").clicked() { powerups_ativos.fill(true); }
                                if widgets::gtk_button_flat(ui, "Nenhum").clicked() { powerups_ativos.fill(false); }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.checkbox(&mut powerups_ativos[0], "1 Lento");
                                ui.checkbox(&mut powerups_ativos[1], "2 Íman");
                                ui.checkbox(&mut powerups_ativos[2], "3 Multibola");
                                ui.checkbox(&mut powerups_ativos[3], "4 Raquete");
                                ui.checkbox(&mut powerups_ativos[4], "5 Torch");
                                ui.checkbox(&mut powerups_ativos[5], "6 Laser");
                                ui.checkbox(&mut powerups_ativos[6], "7 Bomba");
                                ui.checkbox(&mut powerups_ativos[7], "8 Míssil");
                                ui.checkbox(&mut powerups_ativos[8], "9 Escudo");
                            });
                            ui.add_space(8.0);
                            if widgets::gtk_button_flat(ui, "Editor de níveis").clicked() {
                                widgets::adw_toast(ctx, "Editor de níveis ainda não implementado");
                            }
                        });
                    });

                ui.add_space(16.0);

                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(27, 31, 43))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(85, 65, 105)))
                    .corner_radius(egui::CornerRadius::same(16))
                    .inner_margin(egui::Margin::same(18))
                    .show(ui, |ui| {
                        ui.set_width(385.0);
                        ui.set_min_height(360.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("✦  SPACE INVADERS").monospace().size(23.0).strong().color(egui::Color32::from_rgb(255, 100, 190)));
                            ui.add_space(5.0);
                            ui.label(egui::RichText::new("Arcade clássico • 1978").size(13.0).color(egui::Color32::GRAY));
                            ui.add_space(14.0);
                            ui.label(egui::RichText::new("Defende a Terra. Abate as vagas de invasores e não deixes que cheguem à superfície.").size(14.0));
                            ui.add_space(18.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("◈").size(44.0).color(egui::Color32::from_rgb(90, 255, 120)));
                                ui.label(egui::RichText::new("OVNI • ESCUDOS\nRECORDES • CÓDIGOS SECRETOS").monospace().size(12.0).color(egui::Color32::from_rgb(175, 185, 200)));
                            });
                            ui.add_space(24.0);
                            if widgets::gtk_button_suggested(ui, "Jogar Space Invaders").clicked() {
                                *tela = Tela::SpaceInvaders(SpaceInvaders::novo());
                            }
                            ui.add_space(14.0);
                            ui.label(egui::RichText::new("Controlos").strong().size(12.0).color(egui::Color32::from_rgb(180, 190, 210)));
                            ui.label(egui::RichText::new("← → ou A/D  mover   •   Espaço  disparar").size(12.0).color(egui::Color32::GRAY));
                            ui.label(egui::RichText::new("ESC  regressar ao menu").size(12.0).color(egui::Color32::GRAY));
                        });
                    });
                ui.add_space(8.0);
            });

            ui.add_space(18.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("ARCADE GAMES  •  FREEBSD / RUST").monospace().size(10.0).color(egui::Color32::from_rgb(105, 115, 135)));
            });
            ui.add_space(12.0);
        });
    });
}
