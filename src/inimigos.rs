//! # inimigos.rs
//! Entidades flutuantes (corpos espaciais, aliens, bombas) que desviam a bola.

use crate::ball::Ball;
use crate::constants::*;
use crate::paddle::Paddle;
use eframe::egui;

pub struct Inimigo {
    pub pos: egui::Pos2,
    pub vel: egui::Vec2,
    pub raio: f32,
    pub tipo: TipoInimigo,
    pub ativo: bool,
    pub timer: f32,
}

impl Inimigo {
    pub fn novo(pos: egui::Pos2, tipo: TipoInimigo, velocidade_base: f32) -> Self {
        Self {
            pos,
            vel: egui::Vec2::new(velocidade_base, 20.0),
            raio: 10.0,
            tipo,
            ativo: true,
            timer: 0.0,
        }
    }

    pub fn atualizar(&mut self, dt: f32) {
        self.timer += dt;
        self.pos += self.vel * dt;

        // Rebotar nas paredes laterais do campo de jogo
        if self.pos.x - self.raio < MARGEM_ESQUERDA
            || self.pos.x + self.raio > LARGURA_JOGO - MARGEM_ESQUERDA
        {
            self.vel.x *= -1.0;
        }

        // Descer lentamente periodicamente
        if self.timer > 2.0 {
            self.pos.y += 20.0 * dt;
            self.timer = 0.0;
        }
    }

    pub fn desenhar(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        if !self.ativo {
            return;
        }

        let centro = cursor + self.pos.to_vec2();
        let cor = match self.tipo {
            TipoInimigo::CorpoEspacial => cores.inimigo_corpo_espacial,
            TipoInimigo::Alien => cores.inimigo_alien,
            TipoInimigo::Bomba => cores.inimigo_bomba,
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

    pub fn colide_com_raquete(&self, paddle: &Paddle) -> bool {
        if !self.ativo {
            return false;
        }
        let mais_proximo = egui::Pos2::new(
            self.pos.x.clamp(paddle.left(), paddle.right()),
            self.pos.y.clamp(paddle.top(), paddle.bottom()),
        );
        (self.pos - mais_proximo).length() < self.raio
    }

    pub fn colide_com_bola(&self, ball: &Ball) -> bool {
        if !self.ativo {
            return false;
        }
        (ball.pos - self.pos).length() < ball.raio + self.raio
    }
}

pub struct Inimigos {
    pub items: Vec<Inimigo>,
}

impl Inimigos {
    pub fn novo_nivel_1(nivel: i32) -> Self {
        let qtd = 1 + (nivel / 2).min(4);
        let mut items = Vec::with_capacity(qtd as usize);

        for i in 0..qtd {
            let tipo = match i % 3 {
                0 => TipoInimigo::CorpoEspacial,
                1 => TipoInimigo::Alien,
                _ => TipoInimigo::Bomba,
            };
            let pos = egui::Pos2::new(
                MARGEM_ESQUERDA + 80.0 + i as f32 * 120.0,
                MARGEM_TOPO + 94.0,
            );
            let velocidade = 60.0 + nivel as f32 * 10.0;
            items.push(Inimigo::novo(pos, tipo, velocidade));
        }

        Self { items }
    }

    pub fn atualizar_todos(&mut self, dt: f32) {
        for inimigo in self.items.iter_mut() {
            if inimigo.ativo {
                inimigo.atualizar(dt);
            }
        }
    }

    pub fn desenhar_todos(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        for inimigo in self.items.iter() {
            inimigo.desenhar(painter, cursor, cores);
        }
    }

    pub fn limpar_fora_ecra(&mut self) {
        self.items.retain(|i| i.ativo && i.pos.y < ALTURA_JOGO + 50.0);
    }

    pub fn tem_ativo(&self) -> bool {
        self.items.iter().any(|i| i.ativo)
    }
}
