// Цель: 
//     1. О "Мире": плоскости; по плоскости разбросаны звёзды
//     2. Известно о комете: начальная скорость, ускорение, масса, положение в плоскости.
//     3. Известно о звёздах: их кол-во, массы, положения в плоскости.
// Расскрасить плоскость в несколько(количество звёзд цветов) так,
// что каждая точка плоскости имеет тот цвет, цвет которой принадлежит звезде, на которую комета упала.

// *Звёзды НЕПОДВИЖНЫ

// TODO:
//    1. Зум
//    2. Затемнение
//    3. Перетаскивание звёзд мышкой
//    4. Анимация
//    5. Траектория по клику

use rayon::prelude::*;
use minifb::{Key, Window, WindowOptions};
const WIDTH: usize = 320;
const HEIGHT: usize = 180;

const E: f64 = 5.0; // Звезда - не точка, а окружность
const G: f64 = 1.0;
const CS: usize = 3; // Количество звёзд
const DT: f64 = 0.002;
const M: f64 = 0.7; // Масса кометы
const K: f64 = 0.3; // Коэффицент трения

// о комете
const VX: f64 = 5.0; // Проекция скорости  (OX)
const VY: f64 = -2.5; // Проекция скорости  (OY)
const AX: f64 = 0.0; // Проекция ускорения (OX)
const AY: f64 = 1.5; // Проекция ускорения (OY)

// звёзды
const STARS: [Star; CS] = [
    Star { x: 160.0, y: 35.0,  m: 4.7e3 },
    Star { x: 208.0, y: 118.0, m: 2.3e3 },
    Star { x: 112.0, y: 118.0, m: 1.2e3 },
];
const COLORS: [(u8, u8, u8); CS] = [
    (230, 25, 75),  // красный
    (60, 180, 75),  // зелёный
    (0, 130, 200),  // синий
];


#[derive(Debug, Clone, PartialEq)]
struct Star {
    x: f64, 
    y: f64,
    m: f64
} 
impl Star {
    fn new(x: f64, y: f64, m: f64) -> Self {
        Self { x: x, y: y, m: m }
    }
}

// r, g, b в RRGGBB
fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

fn simulate(mut x: f64, mut y: f64) -> (u8, u8, u8){
    let mut ax: f64 = AX;
    let mut ay: f64 = AY;
    let mut vx: f64 = VX;
    let mut vy: f64 = VY;

    // let mut r: Vec<f64> = vec![0.0; CS]; // Вектор расстояний от кометы до звёзд
    // let mut f: Vec<(f64, f64)> = vec![(0.0, 0.0); CS]; // Силы притяжения между кометой и звёздами

    let mut t: f64 = 0.0;

    while t < 100.0 {
        let mut r: f64;
        let mut f: (f64, f64);
        t += DT;

        for i in 0..CS {
            let dx = STARS[i].x - x;
            let dy = STARS[i].y - y;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq <= E * E {
                return COLORS[i];
            }
        }
        
        // Считаем растояние от точек до кометы и
        // силы между звёздами и кометой
        for i in 0..CS {
            r = ((STARS[i].x - x) * (STARS[i].x - x) + (STARS[i].y - y) * (STARS[i].y - y)).sqrt();

            let diff: (f64, f64) = (STARS[i].x - x, STARS[i].y - y); // diff - вектор от кометы до звезды
            let fl: f64 = G * STARS[i].m * M / (r * r); // Длина силы
            f = (diff.0 * fl / r, diff.1 * fl / r); // Масштабируем diff в нужный размер

            ax += f.0 / M; // Считаем суммарное ускорение по OX
            ay += f.1 / M; //                             по OY
        }

        ax -= K * vx / M;
        ay -= K * vy / M;

        vx += ax * DT; // Новая скорость (OX)
        vy += ay * DT; // Новая скорость (OY) 

        x += vx * DT; // Новая координата x
        y += vy * DT; // Новая координата y

        ax = AX;
        ay = AY;
    }
    (255, 255, 255)
}

fn pixel(i: usize) -> (u8, u8, u8) {
    let px = i % WIDTH;
    let py = i / WIDTH;
    simulate(px as f64 + 0.5, py as f64 + 0.5)
}

fn main() {
    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut img = image::RgbImage::new(WIDTH as u32, HEIGHT as u32);

    let pixels: Vec<(u8, u8, u8)> = (0..WIDTH * HEIGHT).into_par_iter().map(pixel).collect();

    for py in 0..HEIGHT {
            for px in 0..WIDTH {
                let c = pixels[py * WIDTH + px];
                buffer[py * WIDTH + px] = rgb(c.0, c.1, c.2);
                img.put_pixel(px as u32, py as u32, image::Rgb([c.0, c.1, c.2]));
                for i in 0..CS {
                    if (STARS[i].x - px as f64 + 0.5) * (STARS[i].x - px as f64 + 0.5) + (STARS[i].y - py as f64 + 0.5) * (STARS[i].y - py as f64 + 0.5) <= E * E {
                        buffer[py * WIDTH + px] = rgb(0, 0, 0);
                        img.put_pixel(px as u32, py as u32, image::Rgb([0, 0, 0]));
                    }
                }
            }
        }
    let _ = std::fs::create_dir_all("results");
    img.save(format!("results/star_map_{}_{}x{}.png", CS, WIDTH, HEIGHT)).expect("Не удалось сохранить картинку");
    let mut window = Window::new("Star Map", WIDTH, HEIGHT, WindowOptions::default())
        .expect("Окно не открылось.");
    window.set_target_fps(10);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}