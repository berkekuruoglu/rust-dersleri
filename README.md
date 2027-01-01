# Rust Dersleri — 2027 Öğrenme Yolculuğu

2027 yılı boyunca her gün düzenli olarak Rust çalışmak, [Brown Üniversitesi Etkileşimli Rust Kitabı](https://rust-book.cs.brown.edu/) üzerinden bölüm bölüm ilerlemek ve kendi Rust projelerimi geliştirmek için oluşturduğum çalışma deposu.

## Klasör Yapısı

- `bolum_XX/` — Kitabın her bölümü için ayrı bir Cargo paketi (Cargo Workspace yapısı)
- [yapmak-istedigim-projeler/](./yapmak-istedigim-projeler/README.md) — Rust ile geliştirmek istediğim proje fikirleri ve tasarımları (ilk proje: [Diadust](./yapmak-istedigim-projeler/diadust/README.md))

## Hızlı Komutlar

```powershell
# İlgili bölümü çalıştır
cargo run -p bolum_01

# Hızlı derleme kontrolü yap
cargo check -p bolum_01

# Kodu otomatik biçimlendir
cargo fmt
```

## Tekrar Edilecekler

- [ ] **Bölüm 1.3 — Cargo mantığı:** `Cargo.toml`, `Cargo.lock`, `target/` yapısı ile `cargo check` / `build` / `run` / `--release` komutlarının rolleri.

## Kitap İlerleme Takibi (Brown Interactive Rust Book)

| Bölüm | Konu | Kaynak | Klasör | Durum |
| :--- | :--- | :--- | :--- | :--- |
| 01 | Başlangıç (*Getting Started*) | [Bölüm 1](https://rust-book.cs.brown.edu/ch01-00-getting-started.html) | [bolum_01](./bolum_01) | Tamamlandı |
| 02 | Tahmin Oyunu (*Programming a Guessing Game*) | [Bölüm 2](https://rust-book.cs.brown.edu/ch02-00-guessing-game-tutorial.html) | [bolum_02](./bolum_02) | Devam ediyor |
| 03 | Temel Programlama Kavramları (*Common Programming Concepts*) | [Bölüm 3](https://rust-book.cs.brown.edu/ch03-00-common-programming-concepts.html) | — | Bekliyor |
| 04 | Sahipliği Anlamak (*Understanding Ownership*) | [Bölüm 4](https://rust-book.cs.brown.edu/ch04-00-understanding-ownership.html) | — | Bekliyor |
| 05 | Yapılar (*Using Structs to Structure Related Data*) | [Bölüm 5](https://rust-book.cs.brown.edu/ch05-00-structs.html) | — | Bekliyor |
| 06 | Enumlar ve Örüntü Eşleme (*Enums and Pattern Matching*) | [Bölüm 6](https://rust-book.cs.brown.edu/ch06-00-enums.html) | — | Bekliyor |
| 07 | Paketler, Crate'ler ve Modüller (*Packages, Crates, and Modules*) | [Bölüm 7](https://rust-book.cs.brown.edu/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html) | — | Bekliyor |
| 08 | Yaygın Koleksiyonlar (*Common Collections*) | [Bölüm 8](https://rust-book.cs.brown.edu/ch08-00-common-collections.html) | — | Bekliyor |
| 09 | Hata Yönetimi (*Error Handling*) | [Bölüm 9](https://rust-book.cs.brown.edu/ch09-00-error-handling.html) | — | Bekliyor |
| 10 | Genel Tipler, Trait'ler ve Ömürler (*Generic Types, Traits, and Lifetimes*) | [Bölüm 10](https://rust-book.cs.brown.edu/ch10-00-generics.html) | — | Bekliyor |
| 11 | Otomatik Testler (*Writing Automated Tests*) | [Bölüm 11](https://rust-book.cs.brown.edu/ch11-00-testing.html) | — | Bekliyor |
| 12 | Komut Satırı Projesi (*An I/O Project: Building a Command Line Program*) | [Bölüm 12](https://rust-book.cs.brown.edu/ch12-00-an-io-project.html) | — | Bekliyor |
| 13 | Fonksiyonel Özellikler: İteratörler ve Closure'lar (*Functional Language Features*) | [Bölüm 13](https://rust-book.cs.brown.edu/ch13-00-functional-features.html) | — | Bekliyor |
| 14 | Cargo ve Crates.io (*More about Cargo and Crates.io*) | [Bölüm 14](https://rust-book.cs.brown.edu/ch14-00-more-about-cargo.html) | — | Bekliyor |
| 15 | Akıllı İşaretçiler (*Smart Pointers*) | [Bölüm 15](https://rust-book.cs.brown.edu/ch15-00-smart-pointers.html) | — | Bekliyor |
| 16 | Korkusuz Eşzamanlılık (*Fearless Concurrency*) | [Bölüm 16](https://rust-book.cs.brown.edu/ch16-00-concurrency.html) | — | Bekliyor |
| 17 | Asenkron Programlama Temelleri (*Async, Await, Futures, and Streams*) | [Bölüm 17](https://rust-book.cs.brown.edu/ch17-00-async-await.html) | — | Bekliyor |
| 18 | Nesne Yönelimli Özellikler (*Object Oriented Programming Features*) | [Bölüm 18](https://rust-book.cs.brown.edu/ch18-00-oop.html) | — | Bekliyor |
| 19 | Örüntüler ve Eşleme (*Patterns and Matching*) | [Bölüm 19](https://rust-book.cs.brown.edu/ch19-00-patterns.html) | — | Bekliyor |
| 20 | İleri Özellikler (*Advanced Features*) | [Bölüm 20](https://rust-book.cs.brown.edu/ch20-00-advanced-features.html) | — | Bekliyor |
| 21 | Final Projesi: Çok İş Parçacıklı Web Sunucusu (*Building a Multithreaded Web Server*) | [Bölüm 21](https://rust-book.cs.brown.edu/ch21-00-final-project-a-web-server.html) | — | Bekliyor |
