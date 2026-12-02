//! # bricks.rs
//! Grelha de tijolos: tipos, colisão AABB e desenho com efeito 3D (sombra + borda).

use crate::ball::Ball;
use crate::constants::*;
use eframe::egui;

pub struct Brick {
    pub rect: egui::Rect,
    pub vida: i32,
    pub tipo: TipoTijolo,
    pub visivel: bool,
    pub cor_base: egui::Color32,
}

impl Brick {
    pub fn center(&self) -> egui::Pos2 {
        self.rect.center()
    }
}

pub struct Bricks {
    pub bricks: Vec<Brick>,
}

impl Bricks {
    pub fn novo_nivel_1() -> Self {
        let mut bricks = Vec::with_capacity(TIJOLOS_LINHAS * TIJOLOS_COLUNAS);

        for row in 0..TIJOLOS_LINHAS {
            for col in 0..TIJOLOS_COLUNAS {
                let x = MARGEM_ESQUERDA + col as f32 * (TIJOLOS_LARGURA + TIJOLOS_ESPACO);
                let y = MARGEM_TOPO + 34.0 + row as f32 * (TIJOLOS_ALTURA + TIJOLOS_ESPACO);
                let rect = egui::Rect::from_min_size(
                    egui::Pos2::new(x, y),
                    egui::Vec2::new(TIJOLOS_LARGURA, TIJOLOS_ALTURA),
                );

                let tipo = match (row, col) {
                    (_, c) if c % 5 == 0 => TipoTijolo::Obstaculo,
                    (r, _) if r % 3 == 0 => TipoTijolo::Duplo,
                    (r, c) if (r + c) % 4 == 0 => TipoTijolo::Especial,
                    _ => TipoTijolo::Normal,
                };

                let (vida, cor_base) = match tipo {
                    TipoTijolo::Normal => (1, cores().tijolo_normal),
                    TipoTijolo::Duplo => (2, cores().tijolo_duplo),
                    TipoTijolo::Obstaculo => (i32::MAX, cores().tijolo_obstaculo),
                    TipoTijolo::Especial => (1, cores().tijolo_especial),
                };

                bricks.push(Brick {
                    rect,
                    vida,
                    tipo,
                    visivel: true,
                    cor_base,
                });
            }
        }

        Self { bricks }
    }

    pub fn desenhar(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        for b in self.bricks.iter() {
            if !b.visivel {
                continue;
            }

            let r = egui::Rect::from_min_size(
                cursor + b.rect.min.to_vec2(),
                b.rect.size(),
            );

            // Sombra projetada (efeito 3D)
            let sombra = r.translate(egui::Vec2::new(2.0, 2.0));
            painter.rect_filled(sombra, 2.0, cores.tijolo_sombra);

            // Cor com leve escurecimento se já levou dano
            let cor = if b.vida < b.max_vida() {
                b.cor_base.linear_multiply(0.7)
            } else {
                b.cor_base
            };

            // Corpo do tijolo
            painter.rect_filled(r.shrink(1.0), 2.0, cor);

            // Borda elevada (brilho na aresta superior/esquerda)
            painter.rect_stroke(
                r,
                2.0,
                egui::Stroke::new(1.0_f32, cor),
                egui::StrokeKind::Inside,
            );
        }
    }

    /// Colisão AABB bola vs tijolos. Devolve o índice do tijolo atingido e o tipo,
    /// para o chamador aplicar dano fora do empréstimo imutável.
    pub fn colide(&self, ball: &Ball) -> Option<(usize, TipoTijolo)> {
        for (idx, b) in self.bricks.iter().enumerate() {
            if !b.visivel {
                continue;
            }

            let overlap_x = (ball.right() - b.rect.left()).min(b.rect.right() - ball.left());
            let overlap_y = (ball.bottom() - b.rect.top()).min(b.rect.bottom() - ball.top());

            if overlap_x > 0.0 && overlap_y > 0.0 {
                return Some((idx, b.tipo));
            }
        }
        None
    }

    pub fn todos_destruidos_ou_indestrutiveis(&self) -> bool {
        self.bricks.iter().all(|b| !b.visivel || b.tipo == TipoTijolo::Obstaculo)
    }

    pub fn contar_restantes(&self) -> usize {
        self.bricks.iter().filter(|b| b.visivel && b.tipo != TipoTijolo::Obstaculo).count()
    }
}

// Helper para aceder às cores (evita passar Cores por todo lado)
fn cores() -> &'static Cores {
    // Usamos uma instância estática simples; em produção podia ser passado por argumento
    static CORES: std::sync::OnceLock<Cores> = std::sync::OnceLock::new();
    CORES.get_or_init(Cores::neon)
}

// Adicionar max_vida a Brick via método (não está no struct, então calculado aqui)
impl Brick {
    pub fn max_vida(&self) -> i32 {
        match self.tipo {
            TipoTijolo::Normal => 1,
            TipoTijolo::Duplo => 2,
            TipoTijolo::Obstaculo => i32::MAX,
            TipoTijolo::Especial => 1,
        }
    }
}

// Re-exportar tipos para uso em impact.rs
pub use crate::constants::TipoTijolo;
