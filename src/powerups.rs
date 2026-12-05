//! # powerups.rs
//! Cápsulas de poderes que caem dos tijolos destruídos.
//! Letras: M=Multiball, A=Alargamento, D=Bola Destruidora, C=Canhão, V=Vida, S=Velocidade Lenta

use crate::constants::*;
use crate::paddle::Paddle;
use eframe::egui;

pub struct PowerUp {
    pub pos: egui::Pos2,
    pub vel: egui::Vec2,
    pub tipo: TipoPowerUp,
    pub ativo: bool,
    pub raio: f32,
    pub letra: char,
    pub cor: egui::Color32,
}

impl PowerUp {
    pub fn novo(pos: egui::Pos2, tipo: TipoPowerUp, seed: &mut u32) -> Self {
        let vel_x = (*seed as f32).sin() * 40.0 - 20.0;
        *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);

        let (letra, cor) = match tipo {
            TipoPowerUp::Multibola => ('M', egui::Color32::from_rgb(0xFF, 0xE4, 0x5C)),
            TipoPowerUp::RaqueteLarga => ('A', egui::Color32::from_rgb(0x2E, 0xC2, 0x7E)),
            TipoPowerUp::VelocidadeLenta => ('S', egui::Color32::from_rgb(0x78, 0xAE, 0xED)),
            TipoPowerUp::VidaExtra => ('V', egui::Color32::from_rgb(0xF6, 0x61, 0x51)),
            TipoPowerUp::BolaDestruidora => ('D', egui::Color32::from_rgb(0xE0, 0x1B, 0x24)),
            TipoPowerUp::Canhao => ('C', egui::Color32::from_rgb(0xFF, 0xD7, 0x00)),
            TipoPowerUp::RaquetePequena => ('R', egui::Color32::from_rgb(0xD5, 0x61, 0x99)),
            TipoPowerUp::Ima => ('I', egui::Color32::from_rgb(0x00, 0xD9, 0xFF)),
            TipoPowerUp::Torch => ('T', egui::Color32::YELLOW),
            TipoPowerUp::Laser => ('L', egui::Color32::LIGHT_RED),
            TipoPowerUp::SmartBomb => ('B', egui::Color32::from_rgb(0xFF, 0x80, 0x00)),
            TipoPowerUp::Missile => ('R', egui::Color32::from_rgb(0xFF, 0xA0, 0x30)),
            TipoPowerUp::ForceField => ('F', egui::Color32::LIGHT_BLUE),
        };

        Self {
            pos,
            vel: egui::Vec2::new(vel_x, POWERUP_VELOCIDADE_QUEDA),
            tipo,
            ativo: true,
            raio: POWERUP_RAIO * 1.5,
            letra,
            cor,
        }
    }

    pub fn atualizar(&mut self, dt: f32) {
        self.pos += self.vel * dt;

        let limite_esquerdo = MARGEM_ESQUERDA + self.raio;
        let limite_direito = LARGURA_JOGO - MARGEM_ESQUERDA - self.raio;

        if self.pos.x < limite_esquerdo {
            self.pos.x = limite_esquerdo;
            self.vel.x = self.vel.x.abs();
        } else if self.pos.x > limite_direito {
            self.pos.x = limite_direito;
            self.vel.x = -self.vel.x.abs();
        }
    }

    pub fn desenhar(&self, painter: &egui::Painter, offset: egui::Pos2) {
        if !self.ativo {
            return;
        }

        let centro = offset + self.pos.to_vec2();
        let lado = self.raio * 2.0;
        let rect = egui::Rect::from_center_size(centro, egui::Vec2::splat(lado));
        let sombra = rect.translate(egui::Vec2::new(1.5, 2.0));

        // Cápsula arcade: quadrado colorido com a letra do poder.
        painter.rect_filled(
            sombra,
            2.0,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, 130),
        );
        painter.rect_filled(rect, 2.0, self.cor.linear_multiply(0.72));
        painter.rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(1.5, self.cor),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            self.letra.to_string(),
            egui::FontId::new(self.raio * 1.35, egui::FontFamily::Monospace),
            egui::Color32::WHITE,
        );
    }

    pub fn verificar_apanha(&self, paddle: &Paddle) -> bool {
        if !self.ativo {
            return false;
        }

        // Colisão círculo/rectângulo: toda a largura da raquete pode apanhar a cápsula.
        let ponto_proximo = egui::Pos2::new(
            self.pos.x.clamp(paddle.rect.left(), paddle.rect.right()),
            self.pos.y.clamp(paddle.rect.top(), paddle.rect.bottom()),
        );
        (self.pos - ponto_proximo).length_sq() <= self.raio * self.raio
    }
}


pub struct PowerUps {
    pub items: Vec<PowerUp>,
}

impl PowerUps {
    pub fn novo() -> Self {
        Self { items: Vec::new() }
    }

    pub fn atualizar_todos(&mut self, dt: f32) {
        for pu in self.items.iter_mut() {
            if pu.ativo {
                pu.atualizar(dt);
            }
        }
    }

    pub fn desenhar_todos(&self, painter: &egui::Painter, offset: egui::Pos2) {
        for pu in self.items.iter() {
            pu.desenhar(painter, offset);
        }
    }

    pub fn verificar_apanha_todos(&mut self, paddle: &Paddle) -> Option<TipoPowerUp> {
        for pu in self.items.iter_mut() {
            if pu.ativo && pu.verificar_apanha(paddle) {
                pu.ativo = false;
                return Some(pu.tipo);
            }
        }
        None
    }

    pub fn limpar_fora_ecra(&mut self) {
        self.items.retain(|p| p.ativo && p.pos.y < ALTURA_JOGO + 50.0);
    }
}
