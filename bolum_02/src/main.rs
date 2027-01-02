use std::cmp::Ordering; // İki sayıyı karşılaştırınca çıkan "küçük / büyük / eşit" sonuçlarını getirir
use std::io; // Klavyeden yazı okuyabilmek için giriş/çıkış kütüphanesini getirir

use rand::Rng; // Rastgele sayı üretme özelliğini (rand paketinden) kullanıma açar

fn main() { // Her Rust programının çalışmaya başladığı ana fonksiyon
    println!("Guess the number!"); // Ekrana başlık yazar

    // 1 ile 100 arasında (1 ve 100 dahil) rastgele gizli bir sayı üretir ve saklar
    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop { // İçindeki her şeyi "break" görene kadar durmadan tekrar eder
        println!("Please input your guess."); // Kullanıcıdan tahmin ister

        // Kullanıcının yazacağı metni koymak için içi boş, sonradan değişebilir (mut) bir metin kutusu açar
        let mut guess = String::new();

        io::stdin() // Klavye girdisini dinler
            .read_line(&mut guess) // Kullanıcının Enter'a basana kadar yazdığı yazıyı guess kutusuna koyar
            .expect("Failed to read line"); // Okuma sırasında sistem hatası olursa bu mesajla programı durdurur

        // Kullanıcının yazdığı metni (ör. "42\r\n") gerçek bir sayıya (u32) çevirmeyi dener:
        // .trim()  -> baştaki/sondaki boşlukları ve Enter tuşunun eklediği gizli satır sonunu siler ("42" kalır)
        // .parse() -> "42" yazısını 42 sayısına çevirmeyi dener (başarılıysa Ok, başarısızsa Err döner)
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num, // Sayıya çevirme başarılıysa, çıkan sayıyı al ve yeni guess yap
            Err(_) => continue, // Sayı değilse (ör. "selam" yazdıysa) çökme; döngünün başına dönüp tekrar sor
        };

        println!("You guessed: {guess}"); // Kullanıcının girdiği sayıyı ekrana yazar

        // Tahmin (guess) ile gizli sayıyı (secret_number) karşılaştırır
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"), // Tahmin küçükse bunu yazar
            Ordering::Greater => println!("Too big!"), // Tahmin büyükse bunu yazar
            Ordering::Equal => { // Tahmin doğruysa (eşitse):
                println!("You win!"); // Kazandın yazar
                break; // Sonsuz döngüden (loop) çıkar ve program biter
            }
        }
    }
}