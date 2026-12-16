use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent},
    execute, queue,
    style::{self, Stylize},
    terminal::{self, ClearType},
};
use rand::Rng;
use std::fs;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use display::Display;


pub struct CPU {
    registers: [u8; 16],
    index: u16,
    pc: u16,
    memory: [u8; 4096],
    keyboard: [bool; 16],
    delay: u8,
    sound: u8,
    stack_pointer: u8,
    stack: [u16; 16],
    display: [[bool; 64]; 32],
    tela_modificada: bool,
}
impl CPU {
    // functions
    pub fn new() -> CPU{
        CPU{
            registers: [0; 16], 
            index: 0,
            pc: 0,
            memory: [0; 4096],
            keyboard: [false; 16],
            delay: 0,
            sound: 0,
            stack_pointer: 0,
            stack: [0; 16],
            display: [[false; 64]; 32],
            tela_modificada: false
        }
    }
    fn ld_vx_byte(&mut self, vx: u8, value: u8) {
        self.registers[vx as usize] = value;
    }
    fn add_vx_by(&mut self, vx: u8, value: u8) {
        self.registers[vx as usize] = self.registers[vx as usize].wrapping_add(value);
    }
    fn jmp_addr(&mut self, addr: u16) {
        self.pc = addr;
    }
    fn se_vx_byte(&mut self, vx: u8, byte: u8){
        if self.registers[vx as usize] == byte {
            self.pc += 2;
        }
    }
    fn sne_vx_byte(&mut self, vx: u8, byte: u8){
        if self.registers[vx as usize] != byte{
            self.pc += 2;
        }
    }
    fn se_vx_vy(&mut self, vx: u8, vy: u8){
        if self.registers[vx as usize] == self.registers[vy as usize] {
            self.pc += 2;
        }
    }
    fn ld_vx_vy(&mut self, vx: u8, vy: u8) {
        self.registers[vx as usize] = self.registers[vy as usize]
    }
    fn or_vx_vy(&mut self, vx: u8, vy: u8) {
        self.registers[vx as usize] = self.registers[vx as usize] | self.registers[vy as usize];
    }
    fn and_vx_vy(&mut self, vx: u8, vy: u8) {
        self.registers[vx as usize] = self.registers[vx as usize] & self.registers[vy as usize];
    }
    fn xor_vx_vy(&mut self, vx: u8, vy: u8) {
        self.registers[vx as usize] ^= self.registers[vy as usize];
    }
    fn jmp_vzero_addr(&mut self, addr: u16) {
        self.pc = addr + self.registers[0] as u16;
    }
    pub fn load_rom(&mut self, filename: &str){
        let data: Vec<u8> = fs::read(filename).unwrap();

        self.memory = data.try_into().expect("SAAS");
    }
    // display related opcodes
    fn scd_n(&mut self, n: u8) {
        self.display.cursor.y += 1;
    }
    fn cls(&mut self, n: u8) {
        self.display.clear();
    }
    fn scr(&mut self, n: u8) {
        self.display.cursor.x += 4;
    }
    fn scl(&mut self, n: u8) {
        self.display.cursor.x -= 4;
    }
    fn drw(&mut self, vx: u8, vy: u8, n: u8) {
        let sprite = Vec::from(self.memory[self.pc..self.pc + n]);
        self.display.draw(sprite);
    }
}
