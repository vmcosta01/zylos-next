pub struct Cofre {
    pub senha: u32,
}

impl Cofre {
    pub fn novo() -> Self {
        Cofre { senha: 0 }
    }
    pub fn abrir(&self) -> u32 {
        self.senha
    }
    pub fn trancar(&self) {}
    pub fn trocar(&mut self, n: u32) {
        self.senha = n;
    }
}
