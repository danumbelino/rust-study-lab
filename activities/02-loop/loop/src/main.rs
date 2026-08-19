use std::io;

fn main() {
    let mut input = String::new();

    println!("Digite o número da tabuada:");
    io::stdin()
        .read_line(&mut input)
        .expect("Falha ao ler a entrada");

    let valor_tabuada: i32 = input.trim().parse().expect("Digite um número válido: ");
    println!("________________________________________");
    println!("");
    println!(" Mostrando tabuada do {}", valor_tabuada);
    println!("________________________________________");
    println!("");
    for multiplicador in 1..=10 {
        println!(
            " {} x {} = {}",
            multiplicador,
            valor_tabuada,
            multiplicador * valor_tabuada
        );
    }
    println!("________________________________________");
}

/*
fn main() {
    let valor_tabuada: i32 = 2;

    for multiplicador in 1..=10 {
        println!(
            "{} x {} = {}",
            multiplicador,
            valor_tabuada,
            multiplicador * valor_tabuada
        );
    }
}
*/

/*

o que está errado neste exercício que eu fiz:

fn main() {
    let valor_tabuada: i32 =2;
    for multiplicador: i32 in 1..=10 {
        println!("{} x {} = {}", multiplicador, valor_tabuada,  {multiplicador * valor_tabuada})
    }
}

O erro está na declaração do `for`: em Rust você **não coloca tipo na variável de iteração** desse jeito. O resto está quase certo.

## O que está errado

Esta linha:

```rust
for multiplicador: i32 in 1..=10 {
```

não é válida. Em `for`, o compilador infere o tipo do iterador. Então deve ser:

```rust
for multiplicador in 1..=10 {
```

## Outro detalhe

No `println!`, você colocou:

```rust
{multiplicador * valor_tabuada}
```

As chaves extras aí não são necessárias. Basta passar a expressão diretamente.

## Versão corrigida

```rust
fn main() {
    let valor_tabuada: i32 = 2;

    for multiplicador in 1..=10 {
        println!("{} x {} = {}", multiplicador, valor_tabuada, multiplicador * valor_tabuada);
    }
}
```

## O que esse código faz

- `1..=10` cria um intervalo **inclusivo**, ou seja, vai de 1 até 10.
- `multiplicador` recebe cada valor do intervalo.
- O `println!` monta a linha da tabuada.

## Se quiser deixar mais idiomático

Você pode usar nomes mais claros:

```rust
fn main() {
    let numero: i32 = 2;

    for multiplicador in 1..=10 {
        println!("{} x {} = {}", multiplicador, numero, multiplicador * numero);
    }
}
```

## Resumo do erro

- `for multiplicador: i32 in ...` → **inválido**
- `for multiplicador in ...` → **correto**

Se quiser, eu posso também te mostrar **por que o Rust não permite tipar a variável no `for`** e como isso se relaciona com inferência de tipos.

*/
