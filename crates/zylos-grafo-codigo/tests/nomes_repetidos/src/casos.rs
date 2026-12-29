use std::sync::Arc;

use crate::cofre::Cofre;
use crate::diario::Diario;

pub trait Abre {
    fn abrir(&self) -> u32;
}

pub struct Mesa {
    pub diario: Diario,
    pub cofre: Arc<Cofre>,
}

pub struct Sala {
    pub mesa: Mesa,
}

fn escolhido() -> Cofre {
    Cofre::novo()
}

// ESPERADO: Cofre (parâmetro)
pub fn caso_01(x: &Cofre) -> u32 {
    x.abrir()
}

// ESPERADO: Diario (parâmetro mutável)
pub fn caso_02(x: &mut Diario) {
    x.trocar(1);
}

// ESPERADO: Cofre (parâmetro com o caminho inteiro)
pub fn caso_03(x: crate::cofre::Cofre) {
    x.trancar();
}

// ESPERADO: Diario (`let` com tipo)
pub fn caso_04(mesa: Mesa) {
    let x: Diario = mesa.diario;
    x.trancar();
}

// ESPERADO: Cofre (construtor)
pub fn caso_05() -> u32 {
    let x = Cofre::novo();
    x.abrir()
}

// ESPERADO: Diario (literal da struct)
pub fn caso_06() {
    let mut x = Diario { pagina: 3 };
    x.trocar(4);
}

impl Mesa {
    // ESPERADO: Diario (campo do próprio objeto)
    pub fn caso_07(&self) -> u32 {
        self.diario.abrir()
    }

    // ESPERADO: Cofre (campo dentro de `Arc`)
    pub fn caso_08(&self) {
        self.cofre.trancar();
    }
}

// ESPERADO: Diario (campo de campo)
pub fn caso_09(sala: &Sala) -> u32 {
    sala.mesa.diario.abrir()
}

// ESPERADO: Cofre (parâmetro em `Box`)
pub fn caso_10(x: Box<Cofre>) {
    x.trancar();
}

// ESPERADO: Diario (o nome passou a ser outra coisa)
pub fn caso_11(x: Cofre) -> u32 {
    let x = Diario {
        pagina: x.senha,
    };
    x.abrir()
}

// ESPERADO: Cofre (o `x` de dentro do bloco não vaza)
pub fn caso_12(x: Cofre) {
    {
        let x = Diario::novo();
        drop(x);
    }
    x.trancar();
}

// ESPERADO: Diario (closure com tipo)
pub fn caso_13() -> impl Fn(&Diario) -> u32 {
    |x: &Diario| x.abrir()
}

// ESPERADO: possivel (genérico)
pub fn caso_14<T: Abre>(x: T) -> u32 {
    x.abrir()
}

// ESPERADO: possivel (qualquer um que tenha o trait)
pub fn caso_15(x: &dyn Abre) -> u32 {
    x.abrir()
}

// ESPERADO: possivel (retorno de função, sem tipo escrito aqui)
pub fn caso_16() {
    let x = escolhido();
    x.trancar();
}

// ESPERADO: possivel (item de lista)
pub fn caso_17(xs: Vec<Cofre>) {
    for x in xs {
        x.trancar();
    }
}

// ESPERADO: possivel (closure sem tipo)
pub fn caso_18(xs: &[Diario]) {
    xs.iter().for_each(|x| x.trancar());
}

// ESPERADO: possivel (o `x` de dentro cobre o de fora, e não tem tipo escrito)
pub fn caso_19(x: &Cofre, y: Option<Diario>) {
    if let Some(x) = y {
        x.trancar();
    } else if x.senha > 0 {
        drop(x);
    }
}

// ESPERADO: possivel (retorno de método)
pub fn caso_20(y: Option<Cofre>) -> u32 {
    y.unwrap().abrir()
}
