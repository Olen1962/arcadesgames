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

        Self {
            pos,
            vel: egui::Vec2::new(vel_x, POWERUP_VELOCIDADE_QUEDA),
            tipo,
            ativo: true,
            raio: POWERUP_RAIO * 1.5,
            letra: '$',
            cor: egui::Color32::YELLOW,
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
        let tempo = painter.ctx().input(|i| i.time);
        let ciclo = (tempo / 0.24) as u64;
        let formas = [3usize, 4, 5, 6, 7, 8];
        let indice = (ciclo
            .wrapping_add((self.pos.x as u64).wrapping_mul(17))
            .wrapping_add((self.pos.y as u64).wrapping_mul(31)) as usize)
            % formas.len();
        let lados = formas[indice];
        let rotacao = tempo as f32 * 1.7 + self.pos.x * 0.013;
        let raio = self.raio * 1.25;
        let pontos: Vec<egui::Pos2> = (0..lados)
            .map(|i| {
                let angulo = rotacao
                    + std::f32::consts::TAU * i as f32 / lados as f32;
                centro + egui::Vec2::new(angulo.cos(), angulo.sin()) * raio
            })
            .collect();

        let brilho = self.cor;
        let stroke = egui::Stroke::new(2.2_f32, brilho);
        for i in 0..pontos.len() {
            painter.line_segment(
                [pontos[i], pontos[(i + 1) % pontos.len()]],
                stroke,
            );
        }
        // Pequeno brilho central, sem fundo nem preenchimento.
        painter.circle_stroke(
            centro,
            self.raio * 0.22,
            egui::Stroke::new(1.0_f32, brilho.linear_multiply(0.75)),
        );
    }

    pub fn verificar_apanha(&self, paddle: &Paddle) -> bool {
        if !self.ativo {
            return false;
        }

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
