# Diadust (*Diagram + Dust*)

Cihazın disk kullanımını `dust` gibi hızlı tarayıp koyu arka plan üzerinde etkileşimli, fizik tabanlı neon düğüm diyagramıyla gösteren masaüstü uygulaması.

![Diadust hedef görünüm taslağı](./diadust_taslak.png)

## Tasarım Kararları

| Alan | Karar |
| :--- | :--- |
| **Uygulama Adı** | **Diadust** (*Diagram + Dust*) |
| **Amaç** | Disk kullanımını hızlıca tarayıp etkileşimli, fizik tabanlı neon düğüm grafiğiyle görselleştirmek |
| **Düğüm Modeli** | Klasörler + büyük dosyalar (her klasörde en büyük ilk `N` öğe ayrı daire; kalan küçükler tek bir `"Diğerleri"` düğümünde toplanır). Daire yarıçapı dosya boyutuna karekök/logaritmik orantılı olur |
| **Gezinme** | 2 katmanlı görünüm; bir klasöre **çift tıklayınca** o klasör yeni ana merkez olur (üstte yol çubuğu / Geri tuşuyla yukarı çıkılır) |
| **Fizik Sistemi** | Yay kuvveti (*Hooke*) + düğümler arası itme (*repulsion*) + sönümleme; normal sürüklemede bağlı daireler yay gibi peşinden gelir |
| **`Shift` + Sürükleme** | Yalnızca tutulan daire komşularını çekmeden serbestçe uzar ve fare bırakıldığında o konumda **sabitlenir (`pinned`)**; normal sürükleme veya sağ tıkla serbest bırakılır |
| **Görsel ve Etiketler** | Saf koyu arka plan, neon çizgili/çerçeveli daireler (koyu iç dolgu). Yeterince büyük dairelerde kısa ad + boyut görünür; küçüklerde fareyle üstüne gelince (*hover*) tam bilgi kartı (ad, boyut, yüzde) açılır |
| **Sağ Tık İşlemleri** | Windows Gezgini'nde Aç, Yolu Kopyala, Sabitlemeyi Kaldır, onaylı **Geri Dönüşüm Kutusu'na Taşı** (`trash` crate — kalıcı silme yok) |
| **Başlangıç Ekranı & Genişletilebilirlik** | Hızlı disk/klasör kısayolları (`C:\`, Kullanıcı klasörü) + `Klasör Seç...` + CLI argümanı; tema renkleri (`theme.rs`) ve dil seçimi (`i18n.rs`, TR/EN) ayrı modüllerde tutulur |
| **Planlanan Teknoloji Yığını** | `eframe` / `egui`, `jwalk` (paralel disk tarama), `std::thread` + `mpsc`, `rfd` (klasör seçici), `trash` (Geri Dönüşüm Kutusu) |
