use std::io;

fn main() {
    println!("Calculadora do lulu");

    let select: i32;

    loop {
        println!("digite 1 para soma, 2 para subtrair, 3 para mult e 4 para dividir");

        let mut entrada = String::new();
        io::stdin().read_line(&mut entrada).expect("digita direito");

        let numero: i32 = match entrada.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Digite um numero valido");
                continue; // volta pro inicio do loop
            }
        };

        if numero != 1 && numero != 2 && numero != 3 && numero != 4 {
            println!("Numero invalido, tente novamente");
            continue; // volta pro inicio do loop, pede de novo
        }

        select = numero; // valido! guarda o valor
        break; // sai do loop
    }

    println!("digite o primeiro valor");
    let mut valor_a = String::new();
    io::stdin().read_line(&mut valor_a).expect("digita direito");
    let valor_a: i32 = valor_a.trim().parse().expect("DIGITA DIREITO");

    println!("digite o segundo valor");
    let mut valor_b = String::new();
    io::stdin().read_line(&mut valor_b).expect("digita direito");
    let valor_b: i32 = valor_b.trim().parse().expect("DIGITA DIREITO");

    match select {
        1 => println!("seu resultado e {}", valor_a + valor_b),
        2 => println!("seu resultado e {}", valor_a - valor_b),
        3 => println!("seu resultado e {}", valor_a * valor_b),
        4 => println!("seu resultado e {}", valor_a / valor_b),
        _ => println!("Opcao invalida"),
    }
}
