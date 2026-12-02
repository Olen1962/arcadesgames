//! # powerups.rs
//! Cápsulas que caem dos tijolos destruídos e aplicam melhorias à raquete/bola.

use crate::constants::*;
use crate::paddle::Paddle;
use crate::ball::Ball;
use eframe::egui;

pub struct PowerUp {
    pub pos: egui::Pos2,
    pub vel: egui::Vec2,
    pub tipo: TipoPowerUp,
    pub ativo: bool,
    pub raio: f32,
}

impl PowerUp {
    pub fn novo(pos: egui::Pos2, tipo: TipoPowerUp, seed: &mut u32) -> Self {
        let vel_x = (*seed as f32).sin() * 40.0 - 20.0;
        *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);

        Self {
            pos,
            vel: egui::Vec2::new(vel_x, 120.0),
            tipo,
            ativo: true,
            raio: 7.0,
        }
    }

    pub fn atualizar(&mut self, dt: f32) {
        self.pos += self.vel * dt;
    }

    pub fn desenhar(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        if !self.ativo {
            return;
        }

        let centro = cursor + self.pos.to_vec2();
        let cor = match self.tipo {
            TipoPowerUp::RaqueteLarga => cores.powerup_raquete_larga,
            TipoPowerUp::RaquetePequena => cores.powerup_raquete_pequena,
            TipoPowerUp::VelocidadeLenta => cores.powerup_velocidade_lenta,
            TipoPowerUp::VidaExtra => cores.powerup_vida_extra,
            TipoPowerUp::Multibola => cores.powerup_multibola,
        };

        // Sombra
        let sombra = centro + egui::Vec2::new(1.0, 1.0);
        painter.circle_filled(sombra, self.raio, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 80));

        // Corpo
        painter.circle_filled(centro, self.raio, cor);
        painter.circle_stroke(
            centro,
            self.raio,
            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
        );
    }

    pub fn verificar_apanha(&self, paddle: &Paddle) -> bool {
        if !self.ativo {
            return false;
        }
        (self.pos - paddle.rect.center()).length() < self.raio + RAQUETE_ALTURA * 0.5
    }

    pub fn aplicar(&self, paddle: &mut Paddle, ball: &mut Ball, vidas: &mut i32) {
        match self.tipo {
            TipoPowerUp::RaqueteLarga => {
                paddle.set_largura(paddle.largura_base * 1.5);
            }
            TipoPowerUp::RaquetePequena => {
                paddle.set_largura(paddle.largura_base * 0.6);
            }
            TipoPowerUp::VelocidadeLenta => {
                ball.vel *= 0.6;
            }
            TipoPowerUp::VidaExtra => {
                *vidas += 1;
            }
            TipoPowerUp::Multibola => {
                ball.vel *= 1.2;
            }
        }
    }
}

pub struct PowerUps {
    pub items: Vec<PowerUp>,
}

impl PowerUps {
    pub fn novo() -> Self {
        Self { items: Vec::new() }
    }

    pub fn soltar(&mut self, pos: egui::Pos2, tipo: TipoPowerUp, seed: &mut u32) {
        self.items.push(PowerUp::novo(pos, tipo, seed));
    }

    pub fn atualizar_todos(&mut self, dt: f32) {
        for pu in self.items.iter_mut() {
            if pu.ativo {
                pu.atualizar(dt);
            }
        }
    }

    pub fn desenhar_todos(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        for pu in self.items.iter() {
            pu.desenhar(painter, cursor, cores);
        }
    }

    pub fn verificar_apanha_todos(
        &mut self,
        paddle: &Paddle,
    ) -> Option<(TipoPowerUp, usize)> {
        for (idx, pu) in self.items.iter_mut().enumerate() {
            if pu.ativo && pu.verificar_apanha(paddle) {
                pu.ativo = false;
                return Some((pu.tipo, idx));
            }
        }
        None
    }

    pub fn limpar_fora_ecra(&mut self) {
        self.items.retain(|p| p.ativo && p.pos.y < ALTURA_JOGO + 50.0);
    }
}
