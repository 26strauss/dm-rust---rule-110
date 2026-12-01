// taille du tableau voulu
const N: usize = 10;

// imprime la première ligne et le tableau final
fn main() {
    println!("{:?}", l_init());
    println!("{:?}", tableaufinal());
}

// définit la première ligne
fn l_init() -> [i32;N] {
    let mut linitiale = [0;N];
    linitiale[N-1] = 1;
    linitiale
}

// imprime et renvoie, pour une ligne donnée, la ligne suivante
// selon la règle 110
fn rule(line: [i32;N]) -> [i32;N] {
    let mut lsuivante = [0;N];
    lsuivante[N-1] = 1;
    for i in 0..N-2 {
        match  &line[i..i+3] {
        [1,1,1] => lsuivante[i+1] = 0,
        [1,1,0] => lsuivante[i+1] = 1,
        [1,0,1] => lsuivante[i+1] = 1,
        [1,0,0] => lsuivante[i+1] = 0,
        [0,1,1] => lsuivante[i+1] = 1,
        [0,1,0] => lsuivante[i+1] = 1,
        [0,0,1] => lsuivante[i+1] = 1,
        [0,0,0] => lsuivante[i+1] = 0,
        _ => unreachable!(),
        }
    }
    println!("{:?}", lsuivante);
    lsuivante 
}

// contruit N lignes une à une
fn tableaufinal() {
    let mut tableau: [[i32;N];N] = [[0;N];N];
    tableau[0] = l_init();
    for t in 1..N {
        tableau[t] = rule(tableau[t-1]);
    }
}
