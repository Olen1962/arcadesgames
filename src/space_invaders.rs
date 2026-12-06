//! Space Invaders adaptado ao motor egui/eframe do Arcade-Games.

use crate::audio::WavAudio;

const WAVS: [&str; 8] = [
    "mixkit-laser-gun-shot-3110.wav",
    "mixkit-space-plasma-shot-3002.wav",
    "mixkit-boss-fight-arcade-232.wav",
    "mixkit-chamber-bot-mech-screech-3214.wav",
    "mixkit-negative-game-notification-249.wav",
    "mixkit-negative-game-notification-249(1).wav",
    "mixkit-space-deploy-whizz-3003(1).wav",
    "mixkit-arcade-space-shooter-dead-notification-272(1).wav",
];
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Vec2};

const W: f32 = 800.0;
const H: f32 = 600.0;
const CELL: f32 = 4.0;
const SHIELD_W: usize = 22;
const SHIELD_H: usize = 16;

const INVADER: &[&str] = &[
    "  #   #  ", "   # #   ", "  #####  ", " ## # ## ",
    "#########", "# # # # #", "#       #", "  #   #  ",
];
const PLAYER: &[&str] = &[
    "    #    ", "   ###   ", "   ###   ", "#########", "#########",
];
const UFO: &[&str] = &[
    "     ######     ", "   ##########   ", "  ############  ",
    " ## ## ## ## ## ", "################", "  ###      ###  ", "   #        #   ",
];

#[derive(Clone, Copy)]
struct Shot { x: f32, y: f32, active: bool }
#[derive(Clone, Copy)]
struct Invader { x: f32, y: f32, alive: bool }
struct Shield { x: f32, y: f32, cells: Vec<bool> }
struct Ufo { x: f32, active: bool, dir: f32 }

struct Rng(u64);
impl Rng {
    fn new() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64).unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self(seed.max(1))
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x
    }
    fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.next() % n as u64) as usize } }
}

impl Shield {
    fn new(x: f32, y: f32) -> Self {
        let mut cells = vec![false; SHIELD_W * SHIELD_H];
        for row in 0..SHIELD_H {
            for col in 0..SHIELD_W {
                let mut solid = true;
                let cut = 4;
                if row < cut && (col < cut-row || col >= SHIELD_W-(cut-row)) { solid = false; }
                if row >= SHIELD_H-6 && (SHIELD_W/2-4..SHIELD_W/2+4).contains(&col) { solid = false; }
                cells[row*SHIELD_W+col] = solid;
            }
        }
        Self { x, y, cells }
    }
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        if x+w < self.x || x > self.x+SHIELD_W as f32*CELL ||
           y+h < self.y || y > self.y+SHIELD_H as f32*CELL { return false; }
        let c0=((x-self.x)/CELL).floor().clamp(0.0,SHIELD_W as f32-1.0) as usize;
        let c1=((x+w-self.x)/CELL).floor().clamp(0.0,SHIELD_W as f32-1.0) as usize;
        let r0=((y-self.y)/CELL).floor().clamp(0.0,SHIELD_H as f32-1.0) as usize;
        let r1=((y+h-self.y)/CELL).floor().clamp(0.0,SHIELD_H as f32-1.0) as usize;
        for row in r0..=r1 { for col in c0..=c1 {
            let idx=row*SHIELD_W+col;
            if self.cells[idx] {
                for dr in -3i32..=3 { for dc in -3i32..=3 {
                    let rr=row as i32+dr; let cc=col as i32+dc;
                    if rr>=0 && rr<SHIELD_H as i32 && cc>=0 && cc<SHIELD_W as i32 &&
                       (dr*dr+dc*dc) as f32<=6.25 {
                        self.cells[(rr as usize)*SHIELD_W+(cc as usize)]=false;
                    }
                }}
                return true;
            }
        }}
        false
    }
}

pub struct SpaceInvaders {
    score: u32, hi_score: u32, lives: i32, level: u32,
    player_x: f32, player_y: f32, player_speed: f32,
    lasers: Vec<Shot>, enemy_lasers: Vec<Shot>,
    invaders: Vec<Invader>, shields: Vec<Shield>,
    invader_dir: f32, invader_speed: f32, enemy_shoot_timer: f32,
    ufo: Ufo, ufo_timer: f32, rng: Rng,
    god_mode: bool, paused: bool, game_over: bool, new_record: bool,
    konami_idx: usize, typed: String, message: Option<(String, f32)>,
    color_timer: f32, audio: WavAudio, pub sair_para_menu: bool,
}

impl SpaceInvaders {
    pub fn novo() -> Self {
        let hi_score=std::fs::read_to_string("recorde-space-invaders.txt")
            .ok().and_then(|s|s.trim().parse().ok()).unwrap_or(0);
        let mut game=Self {
            score:0, hi_score, lives:3, level:1, player_x:378.0, player_y:520.0, player_speed:400.0,
            lasers:Vec::new(), enemy_lasers:Vec::new(), invaders:Vec::new(), shields:Vec::new(),
            invader_dir:1.0, invader_speed:50.0, enemy_shoot_timer:0.0,
            ufo:Ufo{x:-100.0,active:false,dir:1.0}, ufo_timer:12.0, rng:Rng::new(),
            god_mode:false, paused:false, game_over:false, new_record:false,
            konami_idx:0, typed:String::new(), message:None, color_timer:0.0,
            audio:WavAudio::novo("Space Invaders", &WAVS), sair_para_menu:false,
        };
        game.reset_wave();
        game
    }

    fn reset_wave(&mut self) {
        self.invaders.clear();
        for row in 0..5 { for col in 0..10 {
            self.invaders.push(Invader{x:80.0+col as f32*60.0,y:70.0+row as f32*45.0,alive:true});
        }}
        self.shields=vec![Shield::new(90.0,430.0),Shield::new(280.0,430.0),
            Shield::new(470.0,430.0),Shield::new(660.0,430.0)];
    }

    fn save_record(&mut self) {
        if self.score>self.hi_score { self.hi_score=self.score; self.new_record=true; }
        let _=std::fs::write("recorde-space-invaders.txt",self.hi_score.to_string());
    }
    fn set_message(&mut self, text:&str, seconds:f32) { self.message=Some((text.to_string(),seconds)); }
    fn efeito(&self, ficheiro:&str, ms:u64, volume:f32) { self.audio.tocar(ficheiro,ms,volume); }

    fn restart(&mut self) {
        self.score=0; self.lives=3; self.level=1; self.player_x=378.0;
        self.lasers.clear(); self.enemy_lasers.clear(); self.invader_speed=50.0;
        self.invader_dir=1.0; self.enemy_shoot_timer=0.0;
        self.ufo=Ufo{x:-100.0,active:false,dir:1.0}; self.ufo_timer=12.0;
        self.god_mode=false; self.paused=false; self.game_over=false; self.new_record=false;
        self.message=None; self.reset_wave();
    }

    fn key_letter(key:egui::Key)->Option<char> {
        Some(match key {
            egui::Key::A=>'A',egui::Key::B=>'B',egui::Key::C=>'C',egui::Key::D=>'D',
            egui::Key::E=>'E',egui::Key::F=>'F',egui::Key::G=>'G',egui::Key::H=>'H',
            egui::Key::I=>'I',egui::Key::J=>'J',egui::Key::K=>'K',egui::Key::L=>'L',
            egui::Key::M=>'M',egui::Key::N=>'N',egui::Key::O=>'O',egui::Key::P=>'P',
            egui::Key::Q=>'Q',egui::Key::R=>'R',egui::Key::S=>'S',egui::Key::T=>'T',
            egui::Key::U=>'U',egui::Key::V=>'V',egui::Key::W=>'W',egui::Key::X=>'X',
            egui::Key::Y=>'Y',egui::Key::Z=>'Z',_=>return None,
        })
    }

    pub fn update(&mut self, ctx:&egui::Context) {
        ctx.request_repaint();
        let dt=ctx.input(|i|i.predicted_dt).clamp(0.0,1.0/30.0);
        self.color_timer+=dt;
        if let Some((_,t))=&mut self.message { *t-=dt; if *t<=0.0 { self.message=None; } }

        let keys=[
            egui::Key::ArrowUp,egui::Key::ArrowUp,egui::Key::ArrowDown,egui::Key::ArrowDown,
            egui::Key::ArrowLeft,egui::Key::ArrowRight,egui::Key::ArrowLeft,egui::Key::ArrowRight,
            egui::Key::B,egui::Key::A,
        ];
        let events=ctx.input(|i| {
            let mut pressed=Vec::new();
            for key in [egui::Key::Escape,egui::Key::Space,egui::Key::Q,egui::Key::R,
                egui::Key::P,egui::Key::G,egui::Key::K,egui::Key::Minus,egui::Key::Plus,
                egui::Key::ArrowUp,egui::Key::ArrowDown,egui::Key::ArrowLeft,egui::Key::ArrowRight,
                egui::Key::A,egui::Key::B,egui::Key::C,egui::Key::D,egui::Key::E,egui::Key::F,
                egui::Key::G,egui::Key::H,egui::Key::I,egui::Key::J,egui::Key::K,egui::Key::L,
                egui::Key::M,egui::Key::N,egui::Key::O,egui::Key::P,egui::Key::Q,egui::Key::R,
                egui::Key::S,egui::Key::T,egui::Key::U,egui::Key::V,egui::Key::W,egui::Key::X,
                egui::Key::Y,egui::Key::Z] {
                if i.key_pressed(key) { pressed.push((key,i.modifiers)); }
            }
            (pressed,i.key_down(egui::Key::ArrowLeft)||i.key_down(egui::Key::A),
             i.key_down(egui::Key::ArrowRight)||i.key_down(egui::Key::D))
        });
        let (pressed,left,right)=events;
        if pressed.iter().any(|(k,_)|*k==egui::Key::Escape) { self.sair_para_menu=true; return; }

        for (key,mods) in pressed.iter().copied() {
            if key==egui::Key::Space && !self.game_over && !self.paused {
                self.lasers.push(Shot{x:self.player_x+20.0,y:self.player_y,active:true});
                self.efeito("mixkit-laser-gun-shot-3110.wav", 180, 0.42);
            }
            if mods.ctrl && key==egui::Key::P { self.paused=!self.paused; }
            if mods.ctrl && key==egui::Key::G {
                self.god_mode=!self.god_mode;
                self.set_message(if self.god_mode {"MODO DEUS ATIVADO"}else{"MODO DEUS DESATIVADO"},3.0);
            }
            if mods.ctrl && key==egui::Key::K && !self.game_over && !self.paused {
                let mut killed=0;
                for inv in &mut self.invaders { if inv.alive { inv.alive=false; killed+=1; } }
                self.score+=killed*50; self.set_message("LIMPEZA TOTAL!",3.0); self.efeito("mixkit-negative-game-notification-249.wav", 420, 0.55);
            }
            if mods.ctrl && key==egui::Key::Minus && self.lives>1 { self.lives-=1; }
            if mods.ctrl && key==egui::Key::Plus { self.lives+=1; }

            if key==egui::Key::R && self.game_over { self.restart(); continue; }

            if key==keys[self.konami_idx] {
                self.konami_idx+=1;
                if self.konami_idx==keys.len() {
                    self.konami_idx=0; self.god_mode=true; self.lives+=30;
                    self.set_message("CODIGO KONAMI! +30 VIDAS",4.0); self.efeito("mixkit-space-deploy-whizz-3003(1).wav", 420, 0.55);
                }
            } else { self.konami_idx=if key==keys[0]{1}else{0}; }

            if let Some(ch)=Self::key_letter(key) {
                self.typed.push(ch); if self.typed.len()>8 { self.typed.drain(..self.typed.len()-8); }
                if self.typed.ends_with("IDKFA") {
                    self.typed.clear(); self.god_mode=true; self.lives=99;
                    for inv in &mut self.invaders { inv.alive=false; }
                    self.set_message("IDKFA! TUDO LIBERADO",4.0); self.efeito("mixkit-boss-fight-arcade-232.wav", 650, 0.48);
                }
                if self.typed.ends_with("FREEBSD") {
                    self.typed.clear(); self.set_message("POWERED BY FREEBSD + RUST",5.0);
                }
            }
        }

        if self.game_over || self.paused { return; }
        if left { self.player_x-=self.player_speed*dt; }
        if right { self.player_x+=self.player_speed*dt; }
        self.player_x=self.player_x.clamp(20.0,736.0);

        for s in &mut self.lasers { s.y-=600.0*dt; if s.y<0.0{s.active=false;} }
        self.lasers.retain(|s|s.active);
        for shot in &mut self.lasers {
            for shield in &mut self.shields { if shield.hit(shot.x,shot.y,4.0,12.0) { shot.active=false; break; } }
        }
        self.lasers.retain(|s|s.active);

        let mut change=false; let mut bottom=false;
        for inv in &self.invaders { if inv.alive {
            if (inv.x>=740.0&&self.invader_dir>0.0)||(inv.x<=20.0&&self.invader_dir<0.0){change=true;}
            if inv.y>=480.0 {bottom=true;}
        }}
        if change { self.invader_dir*=-1.0; for inv in &mut self.invaders {inv.y+=15.0;} }
        if bottom {
            self.lives-=1;
            if self.lives<=0 { self.game_over=true; self.save_record(); self.efeito("mixkit-arcade-fast-game-over-233.wav", 900, 0.58); }
            else { self.reset_wave(); self.invader_speed+=10.0; }
        }
        for inv in &mut self.invaders { if inv.alive {inv.x+=self.invader_dir*self.invader_speed*dt;} }

        if !self.ufo.active {
            self.ufo_timer-=dt;
            if self.ufo_timer<=0.0 {
                self.ufo.active=true; self.ufo.dir=if self.rng.next()%2==0{1.0}else{-1.0};
                self.ufo.x=if self.ufo.dir>0.0{-70.0}else{806.0};
                self.ufo_timer=15.0+(self.rng.next()%10) as f32; self.efeito("mixkit-boss-fight-arcade-232.wav", 650, 0.38);
            }
        } else {
            self.ufo.x+=self.ufo.dir*130.0*dt;
            if self.ufo.x < -80.0 || self.ufo.x>880.0 {self.ufo.active=false;}
        }

        let interval=(1.2-0.1*self.level.saturating_sub(1) as f32).max(0.5);
        self.enemy_shoot_timer+=dt;
        if self.enemy_shoot_timer>interval {
            self.enemy_shoot_timer=0.0;
            let alive:Vec<Invader>=self.invaders.iter().copied().filter(|v|v.alive).collect();
            if !alive.is_empty() {let v=alive[self.rng.below(alive.len())]; self.enemy_lasers.push(Shot{x:v.x+20.0,y:v.y+32.0,active:true});}
        }
        for s in &mut self.enemy_lasers {s.y+=300.0*dt;if s.y>H{s.active=false;}}
        self.enemy_lasers.retain(|s|s.active);
        for shot in &mut self.enemy_lasers {
            for shield in &mut self.shields {if shield.hit(shot.x,shot.y,4.0,12.0){shot.active=false;break;}}
        }
        self.enemy_lasers.retain(|s|s.active);

        let audio = self.audio.clone();
        if !self.god_mode {
            for shot in &mut self.enemy_lasers {
                if shot.active && shot.x+4.0>self.player_x && shot.x<self.player_x+44.0 &&
                   shot.y+12.0>self.player_y && shot.y<self.player_y+32.0 {
                    shot.active=false; self.lives-=1; audio.tocar("mixkit-arcade-space-shooter-dead-notification-272(1).wav", 700, 0.48);
                    if self.lives<=0 { self.game_over=true; self.new_record=self.score>self.hi_score; self.hi_score=self.hi_score.max(self.score); let _=std::fs::write("recorde-space-invaders.txt",self.hi_score.to_string()); self.efeito("mixkit-arcade-fast-game-over-233.wav", 900, 0.58); }
                }
            }
        }
        self.enemy_lasers.retain(|s|s.active);

        if self.ufo.active {
            for shot in &mut self.lasers {
                if shot.active && shot.x+4.0>self.ufo.x && shot.x<self.ufo.x+64.0 &&
                    shot.y+12.0>48.0 && shot.y<76.0 {
                    shot.active=false; self.ufo.active=false;
                    let points=[50,100,150,200,300][self.rng.below(5)]; self.score+=points;
                    self.message=Some((format!("OVNI! +{}",points),3.0)); self.efeito("mixkit-chamber-bot-mech-screech-3214.wav", 500, 0.42); break;
                }
            }
        }
        for shot in &mut self.lasers {
            if !shot.active {continue;}
            for inv in &mut self.invaders {
                if inv.alive && shot.x+4.0>inv.x && shot.x<inv.x+44.0 &&
                   shot.y+12.0>inv.y && shot.y<inv.y+32.0 {
                    inv.alive=false; shot.active=false; self.score+=100; audio.tocar("mixkit-space-plasma-shot-3002.wav", 240, 0.30);
                    if self.score==666 {self.message=Some(("666 - O NUMERO DA BESTA!".to_string(),4.0));}
                    break;
                }
            }
        }
        self.lasers.retain(|s|s.active);
        if self.invaders.iter().all(|v|!v.alive) {
            self.level+=1; self.reset_wave(); self.invader_speed=50.0+(self.level-1) as f32*15.0;
            self.efeito("mixkit-negative-game-notification-249(1).wav", 520, 0.45);
        }
        if self.score>self.hi_score {self.hi_score=self.score;self.new_record=true;let _=std::fs::write("recorde-space-invaders.txt",self.hi_score.to_string());}
    }

    pub fn desenhar(&self, ui:&mut egui::Ui) {
        ui.vertical_centered(|ui| {
            let (rect,_)=ui.allocate_exact_size(Vec2::new(W,H),Sense::hover());
            let p=ui.painter().with_clip_rect(rect);
            p.rect_filled(rect,0.0,Color32::BLACK);
            let origin=rect.min;
            let green=Color32::from_rgb(90,255,120);
            for inv in &self.invaders { if inv.alive {
                draw_sprite(&p,origin+Vec2::new(inv.x,inv.y),INVADER,4.0,Color32::from_rgb(220,50,50));
            }}
            for shield in &self.shields {for row in 0..SHIELD_H {for col in 0..SHIELD_W {
                if shield.cells[row*SHIELD_W+col] {
                    p.rect_filled(Rect::from_min_size(origin+Vec2::new(shield.x+col as f32*CELL,shield.y+row as f32*CELL),Vec2::splat(CELL)),0.0,Color32::from_rgb(50,220,50));
                }
            }}}
            draw_sprite(&p,origin+Vec2::new(self.player_x,self.player_y),PLAYER,4.0,
                if self.god_mode{Color32::from_rgb(255,215,0)}else{Color32::from_rgb(50,220,50)});
            for s in &self.lasers {p.rect_filled(Rect::from_min_size(origin+Pos2::new(s.x,s.y).to_vec2(),Vec2::new(4.0,12.0)),1.0,Color32::from_rgb(255,255,100));}
            for s in &self.enemy_lasers {p.rect_filled(Rect::from_min_size(origin+Pos2::new(s.x,s.y).to_vec2(),Vec2::new(4.0,12.0)),1.0,Color32::from_rgb(255,100,50));}
            if self.ufo.active {draw_sprite(&p,origin+Vec2::new(self.ufo.x,48.0),UFO,4.0,Color32::from_rgb(255,50,255));}

            p.text(origin+Vec2::new(20.0,10.0),Align2::LEFT_TOP,format!("SCORE\n{}\nLEVEL {}",self.score,self.level),FontId::monospace(17.0),green);
            let colors=[Color32::YELLOW,Color32::from_rgb(255,50,50),Color32::from_rgb(50,255,255),
                Color32::from_rgb(255,50,255),Color32::from_rgb(50,255,50),Color32::from_rgb(100,100,255),Color32::WHITE];
            let title_color=colors[((self.color_timer*3.0) as usize)%colors.len()];
            p.text(origin+Vec2::new(400.0,10.0),Align2::CENTER_TOP,"SPACE INVADERS",FontId::monospace(28.0),title_color);
            p.text(origin+Vec2::new(400.0,48.0),Align2::CENTER_TOP,format!("HI {}",self.hi_score),FontId::monospace(16.0),green);
            p.text(origin+Vec2::new(650.0,10.0),Align2::LEFT_TOP,format!("LIVES\n{}",self.lives.max(0)),FontId::monospace(17.0),green);
            if self.god_mode {p.text(origin+Vec2::new(700.0,55.0),Align2::LEFT_TOP,"GOD",FontId::monospace(14.0),Color32::YELLOW);}
            if let Some((msg,_))=&self.message {p.text(origin+Vec2::new(400.0,460.0),Align2::CENTER_TOP,msg,FontId::monospace(19.0),Color32::from_rgb(80,220,255));}
            p.text(origin+Vec2::new(20.0,575.0),Align2::LEFT_TOP,"CTRL+P PAUSA | CTRL+G DEUS | CTRL+K LIMPAR | R REINICIAR | ESC MENU",FontId::monospace(10.0),Color32::GRAY);
            if self.paused && !self.game_over {
                p.rect_filled(rect,0.0,Color32::from_rgba_unmultiplied(0,0,0,155));
                p.text(rect.center(),Align2::CENTER_CENTER,"PAUSED\nCTRL + P PARA CONTINUAR",FontId::monospace(28.0),Color32::YELLOW);
            }
            if self.game_over {
                p.rect_filled(rect,0.0,Color32::from_rgba_unmultiplied(0,0,0,175));
                let mut text="GAME OVER\n\nPRESS R TO RESTART\nESC TO MENU".to_string();
                if self.new_record {text.push_str("\n\nNOVO RECORDE!");}
                p.text(rect.center(),Align2::CENTER_CENTER,text,FontId::monospace(27.0),Color32::from_rgb(255,70,70));
            }
        });
    }
}

fn draw_sprite(p:&egui::Painter, origin:Pos2, sprite:&[&str], size:f32, color:Color32) {
    for (row,line) in sprite.iter().enumerate() {for (col,ch) in line.chars().enumerate() {
        if ch=='#' {p.rect_filled(Rect::from_min_size(origin+Vec2::new(col as f32*size,row as f32*size),Vec2::splat(size)),0.0,color);}
    }}
}
