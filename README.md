# Arcade Games

Coleção de jogos de arcade em Rust + `egui`/`eframe`, com interface visual no estilo **GTK4 / Libadwaita** (Adwaita), testada em **FreeBSD + XFCE**.

## Jogos disponíveis\n\n### Impact!\n

Clone do jogo **Impact!** (1988, ZX Spectrum 48K), publicado pela **Audiogenic Software Ltd** e criado por **Steven Tucker e DL**. Estilo *Breakout* / *Arkanoid*:

- Controla uma raquete para fazer ressaltar uma bola e destruir paredes de tijolos.
- Tijolos normais, duplos (múltiplos impactos), obstáculos indestrutíveis e especiais (soltam power-ups).
- Inimigos: corpos espaciais flutuantes, alienígenas voadores e bombas atordoantes.
- Power-ups: raquete larga/pequena, velocidade lenta, vida extra, multibola.
- Editor de níveis (previsto).

### Space Invaders\n\nAdaptação do clássico arcade de 1978 para o motor `egui`/`eframe` do projecto, sem SDL2. Inclui vagas de invasores, escudos destrutíveis, OVNI, disparos, níveis progressivos, recorde persistente, modo de pausa e códigos secretos.\n\n## Requisitos

- Rust (cargo/rustc) instalado
- FreeBSD (ou Linux) com `egui`/`eframe` a funcionar
- Para fontes Adwaita: `cantarell`, `dejavu`, `noto-sans` ou similar em `/usr/local/share/fonts/`

## Compilar e executar

```bash
cd arcade-games
cargo build --release
cargo run --release
```

## Estrutura

```
arcade-games/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs      # Aplicação principal e menu (estilo Adwaita)
│   ├── libs.rs      # Biblioteca visual GTK4/Libadwaita para egui/eframe
│   └── impact.rs    # Motor e renderização do jogo Impact!
└── .gitignore
```

## Licença

Privado — uso pessoal e educacional.
