//! # powerups.rs
//! Cápsulas que caem dos tijolos destruídos com letras identificativas dentro.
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
        };

        Self {
            pos,
            vel: egui::Vec2::new(vel_x, POWERUP_VELOCIDADE_QUEDA),
            tipo,
            ativo: true,
            raio: POWERUP_RAIO,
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

        // Sombra
        let sombra = centro + egui::Vec2::new(1.0, 1.0);
        painter.circle_filled(sombra, self.raio, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 80));

        // Cápsula principal (círculo com cor do tipo)
        painter.circle_filled(centro, self.raio, self.cor);
        painter.circle_stroke(
            centro,
            self.raio,
            egui::Stroke::new(1.5_f32, egui::Color32::WHITE),
        );

        // Letra identificativa no centro
        let letra_str = self.letra.to_string();
        let galley = painter.layout_no_wrap(
            letra_str,
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
            egui::Color32::BLACK,
        );
        let tamanho_letra = galley.size();
        let pos_letra = egui::Pos2::new(
            centro.x - tamanho_letra.x * 0.5,
            centro.y - tamanho_letra.y * 0.5 + 1.0,
        );
        painter.galley(pos_letra, galley, egui::Color32::BLACK);

        // Brilho pulsante (anel externo)
        let tempo = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f32())
            .unwrap_or(0.0);
        let pulsar = (tempo * 5.0).sin();
        let brilho_raio = self.raio + 2.0 + pulsar.abs() * 2.0;
        painter.circle_stroke(
            centro,
            brilho_raio,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 150)),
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
