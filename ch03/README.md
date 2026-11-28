## シャドーイング
シャードイングは、「同じ意味を持つがデータの型が違う時」に使うのね。

```rust
let port = "8080";
let port: u16 = port.parse();
```

で、ただデータを加工したいだけなら、メソッドチェーンで良い(そりゃあそう)


## 数字
コンパイラ側がオーバーフローするかどうかを検知してくれるのか

## 文と式
文と式は、Rustの特徴的な気がする
```rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is: {y}");
}
```
x + 1 にセミコロンがついていないということで、式として扱われて、式は値に評価されるから、この場合 y は 4 となる。

## 制御フロー
let文内でif式を使うことができるんか？
ifは式だから、let文の右辺に持ってきて結果を片数人代入することができると。

```rust
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {number}");
}
```