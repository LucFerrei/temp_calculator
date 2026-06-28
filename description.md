# Desafio 01 — Calculadora de temperatura

**Conceitos:** funções, tipos primitivos, `match`

## Descrição

Crie um programa que converta temperaturas entre Celsius, Fahrenheit e Kelvin. O usuário passa o valor e a unidade de origem, e o programa exibe as três conversões.

## Esqueleto de código

```rust
fn celsius_para_fahrenheit(c: f64) -> f64 {
    // TODO: implementar
    todo!()
}

fn celsius_para_kelvin(c: f64) -> f64 {
    // TODO: implementar
    todo!()
}

fn converter(valor: f64, unidade: &str) {
    // TODO: normalizar para Celsius, depois converter
    match unidade {
        "C" => { /* ... */ }
        "F" => { /* ... */ }
        "K" => { /* ... */ }
        _   => println!("Unidade inválida"),
    }
}

fn main() {
    converter(100.0, "C");
    converter(32.0, "F");
}
```

## Dicas

- Use `f64` para evitar perda de precisão nas divisões.
- Normalize tudo para Celsius primeiro, depois converta para as outras unidades.
- `match` em `&str` exige os padrões entre aspas duplas.

## Saída esperada (exemplo)

```
100°C = 212.00°F = 373.15K
32°F = 0.00°C = 273.15K
```
