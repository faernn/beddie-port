# Beddie değişiklikleri

Taban: VODKA 0.7.5 (`926b76c`). Değişiklik tarihi: 16 Aralık 2026.

- Launcher: logo, simge, renkler, görünüm görselleri, Exo 2 yazı tipi (OFL, `launcher/src/fonts/Exo2-OFL.txt`), "6 GB" ön ayarı (`launcher/src/graphics-presets.ts`).
- Launcher düzeni: eğik görünüm kartları, üst sekmeler ve alt ayar satırı (`launcher/src/beddie.css`, `shell.ts`, `pages/play.ts`).
- Günlükler sayfası menüden kaldırıldı. Günlük klasörü "⋯" menüsünden açılır.
- Uzman ayarları gizli (`launcher/src/pages/settings/sections.ts` içindeki `everydayKeys`).
- Oyun içi panel: "ember" renk sabitleri (`crates/larp-gpu/src/overlay.rs`).
- Güncelleyici arayüzde kapalı (`launcher/src/brand.ts`). Uygulama kimliği `app.beddie.launcher`.

## İlk sürümden önce

- [ ] Windows'ta derle ve dene. Rust tarafı bu değişikliklerden sonra derlenmedi.
- [ ] Depo adresi belli olunca değiştir: `launcher/src-tauri/src/updater.rs` (`REPO`, `Source`), `main.rs` (`releases`, `fluxer`, `kofi` bağlantıları), `diagnostics.rs` (hata bildirme adresi). Şu an hepsi VODKA'ya gider.
- [ ] 6 GB kartta VRAM, gerçek FPS ve %1 low ölç.
- [ ] Güncelleyiciyi ancak kendi sürüm akışın hazır olunca aç: `BRAND.updates`.
