use eframe::egui;

// -----------------------------------------------------------------------------
// Constantes do jogo (estilo ZX Spectrum 1988 / Breakout)
// -----------------------------------------------------------------------------

const LARGURA_JOGO: f32 = 760.0;
const ALTURA_JOGO: f32 = 520.0;
const MARGEM_ESQUERDA: f32 = 10.0;
const MARGEM_TOPO: f32 = 10.0;

const RAQUETE_ALTURA: f32 = 14.0;
const RAQUETE_LARGURA_BASE: f32 = 90.0;
const RAQUETE_Y: f32 = ALTURA_JOGO - 30.0;
const RAQUETE_VELOCIDADE: f32 = 560.0;

const BOLA_RAIO: f32 = 6.0;
const BOLA_VELOCIDADE_BASE: f32 = 300.0;

const TIJOLOS_COLUNAS: usize = 10;
const TIJOLOS_LINHAS: usize = 6;
const TIJOLOS_LARGURA: f32 = 66.0;
const TIJOLOS_ALTURA: f32 = 20.0;
const TIJOLOS_ESPACO: f32 = 6.0;

#[derive(Clone, Copy, PartialEq)]
enum TipoTijolo {
    Normal,      // 1 impacto
    Duplo,       // 2 impactos
    Obstaculo,   // indestrutível
    Especial,    // solta power-up garantido
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum TipoPowerUp {
    RaqueteLarga,
    RaquetePequena,
    VelocidadeLenta,
    VidaExtra,
    Multibola,
}

#[derive(Clone, Copy, PartialEq)]
enum TipoInimigo {
    CorpoEspacial, // flutua e desvia bola
    Alien,         // voador
    Bomba,         // atordoadora
}

// -----------------------------------------------------------------------------
// Entidades
// -----------------------------------------------------------------------------

struct Tijolo {
    rect: egui::Rect,
    vida: i32,
    tipo: TipoTijolo,
    visivel: bool,
    cor: egui::Color32,
}

struct Bola {
    pos: egui::Pos2,
    vel: egui::Vec2,
    raio: f32,
    ativa: bool,
    presa_raquete: bool, // presa na raquete antes do lançamento
}

struct Raquete {
    rect: egui::Rect,
    largura_base: f32,
}

struct PowerUpObj {
    pos: egui::Pos2,
    vel: egui::Vec2,
    tipo: TipoPowerUp,
    ativo: bool,
    raio: f32,
}

struct Inimigo {
    pos: egui::Pos2,
    vel: egui::Vec2,
    raio: f32,
    tipo: TipoInimigo,
    ativo: bool,
    timer: f32,
}

// -----------------------------------------------------------------------------
// Jogo
// -----------------------------------------------------------------------------

pub struct ImpactGame {
    pontuacao: i32,
    vidas: i32,
    nivel: i32,
    bola: Bola,
    raquete: Raquete,
    tijolos: Vec<Tijolo>,
    power_ups: Vec<PowerUpObj>,
    inimigos: Vec<Inimigo>,
    mensagem: String,
    terminou: bool,
    tempo_mensagem: f32,
    seed: u32, // gerador aleatório simples (sem dependência externa)
}

impl ImpactGame {
    pub fn novo() -> Self {
        let mut jogo = Self {
            pontuacao: 0,
            vidas: 3,
            nivel: 1,
            bola: Bola {
                pos: egui::Pos2::new(LARGURA_JOGO * 0.5, RAQUETE_Y - BOLA_RAIO - 2.0),
                vel: egui::Vec2::ZERO,
                raio: BOLA_RAIO,
                ativa: false,
                presa_raquete: true,
            },
            raquete: Raquete {
                rect: egui::Rect::from_min_size(
                    egui::Pos2::new((LARGURA_JOGO - RAQUETE_LARGURA_BASE) * 0.5, RAQUETE_Y),
                    egui::Vec2::new(RAQUETE_LARGURA_BASE, RAQUETE_ALTURA),
                ),
                largura_base: RAQUETE_LARGURA_BASE,
            },
            tijolos: Vec::new(),
            power_ups: Vec::new(),
            inimigos: Vec::new(),
            mensagem: String::new(),
            terminou: false,
            tempo_mensagem: 0.0,
            seed: 12345,
        };
        jogo.carregar_nivel(1);
        jogo
    }

    // Gerador pseudo-aleatório simples (xorshift) sem dependência externa
    fn random_float(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32) / (u32::MAX as f32)
    }

    fn random_int(&mut self, min: i32, max: i32) -> i32 {
        min + (self.random_float() * (max - min) as f32) as i32
    }

    fn carregar_nivel(&mut self, nivel: i32) {
        self.tijolos.clear();
        self.inimigos.clear();
        self.power_ups.clear();
        self.tempo_mensagem = 0.0;

        for linha in 0..TIJOLOS_LINHAS {
            for coluna in 0..TIJOLOS_COLUNAS {
                let x = MARGEM_ESQUERDA
                    + coluna as f32 * (TIJOLOS_LARGURA + TIJOLOS_ESPACO);
                let y = MARGEM_TOPO + linha as f32 * (TIJOLOS_ALTURA + TIJOLOS_ESPACO);
                let rect = egui::Rect::from_min_size(
                    egui::Pos2::new(x, y),
                    egui::Vec2::new(TIJOLOS_LARGURA, TIJOLOS_ALTURA),
                );

                // Padrão de tijolos por nível
                let tipo = match (linha, coluna) {
                    (_, c) if c % 5 == 0 => TipoTijolo::Obstaculo,
                    (l, _) if l % 3 == 0 => TipoTijolo::Duplo,
                    (l, c) if (l + c) % 4 == 0 => TipoTijolo::Especial,
                    _ => TipoTijolo::Normal,
                };

                let (vida, cor) = match tipo {
                    TipoTijolo::Normal => (1, egui::Color32::from_rgb(0x35, 0x84, 0xE4)),   // azul
                    TipoTijolo::Duplo => (2, egui::Color32::from_rgb(0xD5, 0x61, 0x99)),     // rosa
                    TipoTijolo::Obstaculo => (i32::MAX, egui::Color32::from_rgb(0x6F, 0x83, 0x96)), // slate
                    TipoTijolo::Especial => (1, egui::Color32::from_rgb(0xC8, 0x88, 0x00)),  // amarelo
                };

                self.tijolos.push(Tijolo {
                    rect,
                    vida,
                    tipo,
                    visivel: true,
                    cor,
                });
            }
        }

        // Inimigos por nível
        let qtd_inimigos = 1 + (nivel / 2).min(4);
        for i in 0..qtd_inimigos {
            let tipo = match i % 3 {
                0 => TipoInimigo::CorpoEspacial,
                1 => TipoInimigo::Alien,
                _ => TipoInimigo::Bomba,
            };
            self.inimigos.push(Inimigo {
                pos: egui::Pos2::new(
                    MARGEM_ESQUERDA + 80.0 + i as f32 * 120.0,
                    MARGEM_TOPO + 60.0,
                ),
                vel: egui::Vec2::new(60.0 + nivel as f32 * 10.0, 20.0),
                raio: 10.0,
                tipo,
                ativo: true,
                timer: 0.0,
            });
        }

        // Reset bola
        self.bola.pos = egui::Pos2::new(
            self.raquete.rect.center().x,
            RAQUETE_Y - BOLA_RAIO - 2.0,
        );
        self.bola.vel = egui::Vec2::ZERO;
        self.bola.ativa = false;
        self.bola.presa_raquete = true;

        self.mensagem = format!("Nível {}", nivel);
        self.tempo_mensagem = 2.0;
    }

    pub fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Pedir repaint contínuo enquanto o jogo está a correr
        ctx.request_repaint();

        let dt = ctx.input(|i| i.predicted_dt).clamp(0.0, 1.0 / 30.0);

        // Atualizar tempo de mensagem
        if self.tempo_mensagem > 0.0 {
            self.tempo_mensagem -= dt;
        }

        // Controlo da raquete
        self.controlar_raquete(ctx, dt);

        // Bola presa na raquete antes do lançamento
        if self.bola.presa_raquete {
            self.bola.pos = egui::Pos2::new(
                self.raquete.rect.center().x,
                RAQUETE_Y - BOLA_RAIO - 2.0,
            );
            if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
                self.bola.ativa = true;
                self.bola.presa_raquete = false;
                self.bola.vel = egui::Vec2::new(0.0, -BOLA_VELOCIDADE_BASE);
            }
        } else if self.bola.ativa {
            self.atualizar_bola(dt);
        }

        // Atualizar inimigos
        self.atualizar_inimigos(dt);

        // Atualizar power-ups
        self.atualizar_power_ups(dt);

        // Verificar fim de jogo (bola caiu)
        if self.bola.ativa && self.bola.pos.y > ALTURA_JOGO {
            self.vidas -= 1;
            if self.vidas <= 0 {
                self.terminou = true;
                self.mensagem = "Fim de jogo".to_string();
                self.tempo_mensagem = 2.0;
            } else {
                self.resetar_bola();
            }
        }

        // Verificar se nível completado (todos tijolos não-obstáculo destruídos)
        let todos_destruidos = self
            .tijolos
            .iter()
            .all(|t| !t.visivel || t.tipo == TipoTijolo::Obstaculo);
        if todos_destruidos && self.bola.ativa {
            self.nivel += 1;
            self.carregar_nivel(self.nivel);
        }
    }

    fn controlar_raquete(&mut self, ctx: &egui::Context, dt: f32) {
        let input = ctx.input(|i| {
            let mut v = 0.0;
            if i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A) {
                v -= 1.0;
            }
            if i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D) {
                v += 1.0;
            }
            v
        });

        let dx = input * RAQUETE_VELOCIDADE * dt;
        let mut novo_x = self.raquete.rect.min.x + dx;
        novo_x = novo_x.clamp(
            MARGEM_ESQUERDA,
            LARGURA_JOGO - self.raquete.rect.width() - MARGEM_ESQUERDA,
        );
        // Rect é imutável; reconstruir com novo min_x
        self.raquete.rect = egui::Rect::from_min_size(
            egui::Pos2::new(novo_x, self.raquete.rect.min.y),
            self.raquete.rect.size(),
        );

        if self.bola.presa_raquete {
            self.bola.pos.x = self.raquete.rect.center().x;
        }
    }

    fn atualizar_bola(&mut self, dt: f32) {
        self.bola.pos += self.bola.vel * dt;

        // Colisão paredes esquerda/direita
        if self.bola.pos.x - self.bola.raio < MARGEM_ESQUERDA {
            self.bola.pos.x = MARGEM_ESQUERDA + self.bola.raio;
            self.bola.vel.x *= -1.0;
        }
        if self.bola.pos.x + self.bola.raio > LARGURA_JOGO - MARGEM_ESQUERDA {
            self.bola.pos.x = LARGURA_JOGO - MARGEM_ESQUERDA - self.bola.raio;
            self.bola.vel.x *= -1.0;
        }

        // Colisão topo
        if self.bola.pos.y - self.bola.raio < MARGEM_TOPO {
            self.bola.pos.y = MARGEM_TOPO + self.bola.raio;
            self.bola.vel.y *= -1.0;
        }

        // Colisão raquete
        if self.bola.vel.y > 0.0
            && self.bola.pos.y + self.bola.raio >= self.raquete.rect.top()
            && self.bola.pos.y - self.bola.raio <= self.raquete.rect.bottom()
            && self.bola.pos.x >= self.raquete.rect.left()
            && self.bola.pos.x <= self.raquete.rect.right()
        {
            let relativo = (self.bola.pos.x - self.raquete.rect.center().x)
                / (self.raquete.rect.width() * 0.5);
            let angulo = relativo * std::f32::consts::PI * 0.45; // máximo ~81 graus
            let velocidade = self.bola.vel.length();
            self.bola.vel = egui::Vec2::new(angulo.sin(), -angulo.cos()) * velocidade;
            self.bola.pos.y = self.raquete.rect.top() - self.bola.raio - 1.0;
        }

        // Colisão tijolos — índice-based para evitar borrow checker
        let mut tijolo_a_destruir: Option<usize> = None;
        let mut soltar_pu = false;
        let mut pu_pos: Option<egui::Pos2> = None;
        let mut pontos_ganhos = 0;

        for (idx, tijolo) in self.tijolos.iter().enumerate() {
            if !tijolo.visivel {
                continue;
            }
            if colisao_circulo_ret(self.bola.pos, self.bola.raio, tijolo.rect) {
                // Determinar lado da colisão
                let centro_bola = self.bola.pos;
                let centro_rect = tijolo.rect.center();
                let dx = (centro_bola.x - centro_rect.x).abs();
                let dy = (centro_bola.y - centro_rect.y).abs();

                if dx > dy {
                    self.bola.vel.x *= -1.0;
                } else {
                    self.bola.vel.y *= -1.0;
                }

                pontos_ganhos += match tijolo.tipo {
                    TipoTijolo::Normal => 10,
                    TipoTijolo::Duplo => 20,
                    TipoTijolo::Especial => 50,
                    TipoTijolo::Obstaculo => 0,
                };

                // Precisamos de acesso mutável para mudar vida/visibilidade
                let mut vida_restante = self.tijolos[idx].vida - 1;
                if vida_restante <= 0 {
                    self.tijolos[idx].visivel = false;
                    pontos_ganhos = match tijolo.tipo {
                        TipoTijolo::Normal => 10,
                        TipoTijolo::Duplo => 20,
                        TipoTijolo::Especial => 50,
                        TipoTijolo::Obstaculo => 0,
                    };
                    soltar_pu = self.random_float() < 0.20;
                    pu_pos = Some(tijolo.rect.center());
                } else {
                    self.tijolos[idx].vida = vida_restante;
                    pontos_ganhos += 5;
                }
                self.pontuacao += pontos_ganhos;
                break; // uma colisão por frame
            }
        }

        if soltar_pu {
            if let Some(p) = pu_pos {
                self.soltar_power_up(p);
            }
        }

        // Colisão inimigos
        for inimigo in self.inimigos.iter_mut() {
            if !inimigo.ativo {
                continue;
            }
            if (self.bola.pos - inimigo.pos).length() < self.bola.raio + inimigo.raio {
                self.bola.vel.y *= -1.0;
                self.pontuacao += 15;
                inimigo.ativo = false;
                break;
            }
        }
    }

    fn atualizar_inimigos(&mut self, dt: f32) {
        for inimigo in self.inimigos.iter_mut() {
            if !inimigo.ativo {
                continue;
            }
            inimigo.timer += dt;
            inimigo.pos += inimigo.vel * dt;

            // Rebotar nas paredes laterais
            if inimigo.pos.x - inimigo.raio < MARGEM_ESQUERDA
                || inimigo.pos.x + inimigo.raio > LARGURA_JOGO - MARGEM_ESQUERDA
            {
                inimigo.vel.x *= -1.0;
            }
            // Inimigos descem lentamente
            if inimigo.timer > 2.0 {
                inimigo.pos.y += 20.0 * dt;
                inimigo.timer = 0.0;
            }

            // Inimigo colide com raquete? (perigo)
            if (self.raquete.rect.center() - inimigo.pos).length() < RAQUETE_ALTURA + inimigo.raio {
                inimigo.ativo = false;
                self.vidas = self.vidas.saturating_sub(1);
                self.mensagem = "Inimigo atingiu a raquete!".to_string();
                self.tempo_mensagem = 1.5;
            }
        }
        // Remover inimigos inativos abaixo do ecrã
        self.inimigos.retain(|i| i.ativo && i.pos.y < ALTURA_JOGO + 50.0);
    }

    fn atualizar_power_ups(&mut self, dt: f32) {
        for pu in self.power_ups.iter_mut() {
            if !pu.ativo {
                continue;
            }
            pu.pos += pu.vel * dt;
            // Apanhar pela raquete
            if (pu.pos - self.raquete.rect.center()).length() < pu.raio + RAQUETE_ALTURA * 0.5 {
                pu.ativo = false;
                self.aplicar_power_up(pu.tipo);
                self.mensagem = format!("Power-up: {:?}", pu.tipo);
                self.tempo_mensagem = 1.5;
            }
        }
        self.power_ups
            .retain(|p| p.ativo && p.pos.y < ALTURA_JOGO + 50.0);
    }

    fn soltar_power_up(&mut self, pos: egui::Pos2) {
        let tipo = match self.random_int(0, 5) {
            0 => TipoPowerUp::RaqueteLarga,
            1 => TipoPowerUp::RaquetePequena,
            2 => TipoPowerUp::VelocidadeLenta,
            3 => TipoPowerUp::VidaExtra,
            _ => TipoPowerUp::Multibola,
        };
        let vel_x = self.random_float() * 40.0 - 20.0;
        self.power_ups.push(PowerUpObj {
            pos,
            vel: egui::Vec2::new(vel_x, 120.0),
            tipo,
            ativo: true,
            raio: 7.0,
        });
    }

    fn aplicar_power_up(&mut self, tipo: TipoPowerUp) {
        match tipo {
            TipoPowerUp::RaqueteLarga => {
                self.raquete.rect = egui::Rect::from_min_size(
                    self.raquete.rect.min,
                    egui::Vec2::new(self.raquete.largura_base * 1.5, RAQUETE_ALTURA),
                );
            }
            TipoPowerUp::RaquetePequena => {
                self.raquete.rect = egui::Rect::from_min_size(
                    self.raquete.rect.min,
                    egui::Vec2::new(self.raquete.largura_base * 0.6, RAQUETE_ALTURA),
                );
            }
            TipoPowerUp::VelocidadeLenta => {
                self.bola.vel *= 0.6;
            }
            TipoPowerUp::VidaExtra => {
                self.vidas += 1;
            }
            TipoPowerUp::Multibola => {
                self.bola.vel *= 1.2;
            }
        }
    }

    fn resetar_bola(&mut self) {
        self.bola.pos = egui::Pos2::new(
            self.raquete.rect.center().x,
            RAQUETE_Y - BOLA_RAIO - 2.0,
        );
        self.bola.vel = egui::Vec2::ZERO;
        self.bola.ativa = false;
        self.bola.presa_raquete = true;
    }

    pub fn terminou(&self) -> bool {
        self.terminou
    }

    // -------------------------------------------------------------------------
    // Renderização com egui::Painter
    // -------------------------------------------------------------------------

    pub fn desenhar(&self, ui: &mut egui::Ui) {
        let painter = ui.painter();
        let origem: egui::Vec2 = ui.cursor().min.to_vec2();

        // Fundo do campo de jogo (preto estilo Spectrum)
        let campo = egui::Rect::from_min_size(
            ui.cursor().min,
            egui::Vec2::new(LARGURA_JOGO, ALTURA_JOGO),
        );
        painter.rect_filled(campo, 0.0, egui::Color32::from_rgb(0x0A, 0x0A, 0x12));
        painter.rect_stroke(
            campo,
            0.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x33, 0x33, 0x3B)),
            egui::StrokeKind::Inside,
        );

        // Desenhar tijolos
        for tijolo in self.tijolos.iter() {
            if !tijolo.visivel {
                continue;
            }
            let r = egui::Rect::from_min_size(
                ui.cursor().min + tijolo.rect.min.to_vec2(),
                tijolo.rect.size(),
            );
            painter.rect_filled(r.shrink(1.0), 2.0, tijolo.cor.linear_multiply(0.85));
            painter.rect_stroke(
                r,
                2.0,
                egui::Stroke::new(1.0_f32, tijolo.cor),
                egui::StrokeKind::Inside,
            );
        }

        // Desenhar inimigos
        for inimigo in self.inimigos.iter() {
            if !inimigo.ativo {
                continue;
            }
            let centro = ui.cursor().min + inimigo.pos.to_vec2();
            let cor = match inimigo.tipo {
                TipoInimigo::CorpoEspacial => egui::Color32::from_rgb(0x91, 0x41, 0xAC),
                TipoInimigo::Alien => egui::Color32::from_rgb(0xE6, 0x2D, 0x42),
                TipoInimigo::Bomba => egui::Color32::from_rgb(0xC8, 0x88, 0x00),
            };
            painter.circle_filled(centro, inimigo.raio, cor);
            painter.circle_stroke(
                centro,
                inimigo.raio,
                egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
            );
        }

        // Desenhar power-ups
        for pu in self.power_ups.iter() {
            if !pu.ativo {
                continue;
            }
            let centro = ui.cursor().min + pu.pos.to_vec2();
            let cor = match pu.tipo {
                TipoPowerUp::RaqueteLarga => egui::Color32::from_rgb(0x2E, 0xC2, 0x7E),
                TipoPowerUp::RaquetePequena => egui::Color32::from_rgb(0xE0, 0x1B, 0x24),
                TipoPowerUp::VelocidadeLenta => egui::Color32::from_rgb(0x78, 0xAE, 0xED),
                TipoPowerUp::VidaExtra => egui::Color32::from_rgb(0xF6, 0x61, 0x51),
                TipoPowerUp::Multibola => egui::Color32::from_rgb(0xF9, 0x9F, 0xC9),
            };
            painter.circle_filled(centro, pu.raio, cor);
            painter.circle_stroke(
                centro,
                pu.raio,
                egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
            );
        }

        // Desenhar raquete
        let raquete_r = egui::Rect::from_min_size(
            ui.cursor().min + self.raquete.rect.min.to_vec2(),
            self.raquete.rect.size(),
        );
        painter.rect_filled(
            raquete_r,
            3.0,
            egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
        );
        painter.rect_stroke(
            raquete_r,
            3.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x35, 0x84, 0xE4)),
            egui::StrokeKind::Inside,
        );

        // Desenhar bola
        if self.bola.ativa || self.bola.presa_raquete {
            let bola_centro = ui.cursor().min + self.bola.pos.to_vec2();
            painter.circle_filled(
                bola_centro,
                self.bola.raio,
                egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
            );
        }

        // HUD
        let texto = format!(
            "Impact!  Pontuação: {}  Vidas: {}  Nível: {}",
            self.pontuacao, self.vidas, self.nivel
        );
        painter.text(
            ui.cursor().min + egui::Vec2::new(10.0, -10.0),
            egui::Align2::LEFT_TOP,
            texto,
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
            egui::Color32::WHITE,
        );

        if !self.mensagem.is_empty() && self.tempo_mensagem > 0.0 {
            let alpha = (self.tempo_mensagem.clamp(0.0, 1.0) * 255.0) as u8;
            let cor = egui::Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, alpha);
            let centro_msg = ui.cursor().min
                + egui::Vec2::new(LARGURA_JOGO * 0.5, ALTURA_JOGO * 0.5);
            painter.text(
                centro_msg,
                egui::Align2::CENTER_CENTER,
                &self.mensagem,
                egui::FontId::new(24.0, egui::FontFamily::Proportional),
                cor,
            );
        }

        if self.bola.presa_raquete {
            let centro_ajuda = ui.cursor().min
                + egui::Vec2::new(LARGURA_JOGO * 0.5, ALTURA_JOGO * 0.35);
            painter.text(
                centro_ajuda,
                egui::Align2::CENTER_CENTER,
                "Prima ESPAÇO para lançar",
                egui::FontId::new(16.0, egui::FontFamily::Proportional),
                egui::Color32::from_rgb(0x9A, 0x99, 0x9E),
            );
        }
    }
}

/// Colisão círculo vs retângulo (devolve verdadeiro se sobrepõem)
fn colisao_circulo_ret(centro: egui::Pos2, raio: f32, rect: egui::Rect) -> bool {
    let ponto_mais_proximo = egui::Pos2::new(
        centro.x.clamp(rect.left(), rect.right()),
        centro.y.clamp(rect.top(), rect.bottom()),
    );
    let dist = (centro - ponto_mais_proximo).length();
    dist < raio
}
