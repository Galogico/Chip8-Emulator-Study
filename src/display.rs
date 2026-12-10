use colored::Colorize;

#[derive(Debug, Clone)]
pub struct Cursor {
    pub x: u8,
    pub y: u8,
}

#[derive(Debug, Clone)]
pub struct Display {
    pub height: u8,
    pub width: u8,
    pub cursor: Cursor,
    pub screen: Vec<Vec<u8>>,
}

fn convert_to_bin(number: u8, word_size: u8) -> Vec<u8> {
    let mut result: Vec<u8> = [0].repeat(word_size as usize);
    let mut n = number as u128;
    for i in (0..word_size).rev() {
        let q: u128 = 2_u128.pow(i as u32);
        if n >= q {
            n -= q;
            result[i as usize] = 1;
        }
    }
    result.reverse();
    result
}

fn print_row(row: Vec<&str>) {
    for c in row {
        if c == "*" {
            print!("{}", c.cyan());
        } else {
            print!("{}", c);
        }
    }
    println!(" ");
}

impl Display {
    pub fn new(height: u8, width: u8) -> Self {
        let cursor = Cursor { x: 0, y: 0 };
        let screen = Self::new_screen(height, width);
        Display {
            height,
            width,
            cursor,
            screen,
        }
    }
    fn new_screen(height: u8, width: u8) -> Vec<Vec<u8>> {
        let mut screen: Vec<Vec<u8>> = Vec::new();
        let row = [0].repeat(width.into());
        for _ in 0..height {
            screen.push(row.clone())
        }
        screen
    }

    pub fn clear(&mut self) {
        for i in 0..self.height {
            for j in 0..self.width {
                self.screen[i as usize][j as usize] = 0;
            }
        }
    }
    pub fn draw(&mut self, sprite: Vec<u8>) {
        for sprite_byte in sprite {
            let bits: Vec<u8> = convert_to_bin(sprite_byte, 8);
            for bit in bits {
                self.screen[self.cursor.y as usize][self.cursor.x as usize] ^= bit;
                self.cursor.x += 1;
                if self.cursor.x == self.width {
                    self.cursor.y += 1;
                    self.cursor.x = 0;
                }
                if self.cursor.y == self.height {
                    self.cursor.y = 0;
                }
            }
        }
    }

    pub fn print_hexa(&self, n: &str) {
        let res = match n {
            "0" => [0xF0, 0x90, 0x90, 0x90, 0xF0],
            "1" => [0x20, 0x60, 0x20, 0x20, 0x70],
            "2" => [0xF0, 0x10, 0xF0, 0x80, 0xF0],
            "3" => [0xF0, 0x10, 0xF0, 0x10, 0xF0],
            "4" => [0x90, 0x90, 0xF0, 0x10, 0x10],
            "5" => [0xF0, 0x80, 0xF0, 0x10, 0xF0],
            "6" => [0xF0, 0x80, 0xF0, 0x90, 0xF0],
            "7" => [0xF0, 0x10, 0x20, 0x40, 0x40],
            "8" => [0xF0, 0x90, 0xF0, 0x90, 0xF0],
            "9" => [0xF0, 0x90, 0xF0, 0x10, 0xF0],
            "A" => [0xF0, 0x90, 0xF0, 0x90, 0x90],
            "B" => [0xE0, 0x90, 0xE0, 0x90, 0xE0],
            "C" => [0xF0, 0x80, 0x80, 0x80, 0xF0],
            "D" => [0xE0, 0x90, 0x90, 0x90, 0xE0],
            "E" => [0xF0, 0x80, 0xF0, 0x80, 0xF0],
            "F" => [0xF0, 0x80, 0xF0, 0x80, 0x80],
            _ => [0x00, 0x00, 0x00, 0x00, 0x00],
        };
        self.render(res.to_vec());
    }
    pub fn render(&self, sprite: Vec<u8>) {
        let rows_left = self.height - sprite.len() as u8;
        for row in sprite {
            let bin_word = convert_to_bin(row, self.width);
            let word: Vec<&str> = bin_word
                .iter()
                .map(|x| match x {
                    1 => "*",
                    _ => " ",
                })
                .collect();
            print_row(word);
        }
        for _ in 0..rows_left {
            print_row([" "].repeat(self.width as usize));
        }
    }
}

mod tests {
    use super::*;

    #[test]
    fn test_convert_to_bin_2() {
        let result: Vec<u8> = Vec::from([0, 0, 1, 0, 0, 0, 0, 0]);
        let converted = super::convert_to_bin(0x20, 8);
        assert_eq!(result, converted);
    }

    #[test]
    fn test_convert_to_bin_4_size_4() {
        let result: Vec<u8> = Vec::from([0, 1, 1, 0, 0, 0, 0, 0]);
        let converted = super::convert_to_bin(0x60, 8);
        assert_eq!(result, converted);
    }

    #[test]
    fn test_convert_to_bin_zero() {
        let result: Vec<u8> = Vec::from([0, 0, 0]);
        let converted = super::convert_to_bin(0, 3);
        assert_eq!(result, converted);
    }
    #[test]
    fn test_create_display() {
        let display = Display::new(8, 8);
        assert_eq!(display.screen.len(), 8);
    }
    #[test]
    fn test_draw_sprite() {
        let mut display = Display::new(8, 8);
        let test_screen = [
            [0, 0, 0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0, 1, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
        ];
        let sprite: Vec<u8> = Vec::from([0x01, 0x02]);
        println!("Draw ===============");
        display.draw(sprite);
        assert_eq!(display.screen, test_screen);
    }
}
