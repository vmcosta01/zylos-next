pub struct Diario {
    pub pagina: u32,
}

impl Diario {
    pub fn novo() -> Self {
        Diario { pagina: 0 }
    }
    pub fn abrir(&self) -> u32 {
        self.pagina
    }
    pub fn trancar(&self) {}
    pub fn trocar(&mut self, n: u32) {
        self.pagina = n;
    }
}
