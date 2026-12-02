//! # ball.rs
//! Bola do jogo: física, sub-stepping, ressalto na raquete e desenho com brilho.

use crate::constants::*;
use crate::paddle::Paddle;
use eframe::egui;

#[derive(Clone)]
pub struct Ball {
    pub pos: egui::Pos2,
    pub vel: egui::Vec2,
    pub raio: f32,
    pub velocidade: f32,
    pub ativa: bool,
    pub presa_raquete: bool,
}

impl Ball {
    pub fn novo() -> Self {
        Self {
            pos: egui::Pos2::new(LARGURA_JOGO * 0.5, RAQUETE_Y - BOLA_RAIO - 2.0),
            vel: egui::Vec2::ZERO,
            raio: BOLA_RAIO,
            velocidade: BOLA_VELOCIDADE_BASE,
            ativa: false,
            presa_raquete: true,
        }
    }

    /// Sub-stepping: divide o movimento em N passos pequenos para evitar tunelamento.
    pub fn atualizar(&mut self, paddle: &Paddle, ctx: &egui::Context, steps: usize) {
        if self.presa_raquete {
            self.pos = egui::Pos2::new(paddle.center_x(), paddle.top() - self.raio - 1.0);
            if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
                self.ativa = true;
                self.presa_raquete = false;
                self.vel = egui::Vec2::new(0.0, -self.velocidade);
            }
            return;
        }

        if !self.ativa {
            return;
        }

        let dt = ctx.input(|i| i.predicted_dt).clamp(0.0, 1.0 / 30.0) / steps as f32;
        for _ in 0..steps {
            self.pos += self.vel * dt;

            // Paredes esquerda / direita
            if self.pos.x - self.raio < MARGEM_ESQUERDA {
                self.pos.x = MARGEM_ESQUERDA + self.raio;
                self.vel.x *= -1.0;
            }
            if self.pos.x + self.raio > LARGURA_JOGO - MARGEM_ESQUERDA {
                self.pos.x = LARGURA_JOGO - MARGEM_ESQUERDA - self.raio;
                self.vel.x *= -1.0;
            }

            // Parede topo
            if self.pos.y - self.raio < MARGEM_TOPO {
                self.pos.y = MARGEM_TOPO + self.raio;
                self.vel.y *= -1.0;
            }
        }
    }

    /// Ressalto na raquete: ângulo varia consoante a zona de impacto.
    pub fn bounce_off_paddle(&mut self, paddle: &Paddle) {
        let relativo = (self.pos.x - paddle.center_x()) / (paddle.largura_atual() * 0.5);
        let relativo = relativo.clamp(-1.0, 1.0);
        let angulo = relativo * MAX_BOUNCE_ANGLE;

        self.vel = egui::Vec2::new(angulo.sin(), -angulo.cos()) * self.velocidade;
        self.pos.y = paddle.top() - self.raio - 1.0;
    }

    pub fn desenhar(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        if !self.ativa && !self.presa_raquete {
            return;
        }

        let centro = cursor + self.pos.to_vec2();

        // Brilho externo (várias camadas decrescentes)
        for i in 1..=3 {
            let raio_brilho = self.raio + i as f32 * 2.0;
            let alpha = 100u8.saturating_sub(i as u8 * 30);
            painter.circle_filled(
                centro,
                raio_brilho,
                egui::Color32::from_rgba_unmultiplied(
                    cores.bola_brilho.r(),
                    cores.bola_brilho.g(),
                    cores.bola_brilho.b(),
                    alpha,
                ),
            );
        }

        // Núcleo branco
        painter.circle_filled(centro, self.raio, cores.bola_nucleo);
    }

    pub fn left(&self) -> f32 {
        self.pos.x - self.raio
    }
    pub fn right(&self) -> f32 {
        self.pos.x + self.raio
    }
    pub fn top(&self) -> f32 {
        self.pos.y - self.raio
    }
    pub fn bottom(&self) -> f32 {
        self.pos.y + self.raio
    }
}
