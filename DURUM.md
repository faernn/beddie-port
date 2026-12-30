# Durum

Oturum kesilirse önce bu dosyayı, sonra `KARARLAR.md`'yi oku.

## Bitti
- [x] Launcher'daki konsol ve bellek seçimi native'e gidiyor (`0e93178`)
- [x] 6/8 GB için bellek payı, 1 MB bloklar, canlı doku hedefi (`LARP_SMALL_CARD=1`, varsayılan kapalı)
- [x] Takılan shader yalnızca bir kez, en çok 30 sn bekleniyor
- [x] Native hazırlık penceresinde ve F1 başlığında "Tequila" yerine "Beddie"

Bulutta yalnızca Windows için tür denetimi yapıldı. Paket derlenmedi, Windows testleri çalışmadı, oyunda denenmedi.

## Kaldı (sırayla)
1. [ ] Windows'ta derle, `larp-launcher`, `tequila-pc` ve `larp-gpu` testlerini çalıştır (`legacy_v1_fingerprint` eskiden de kalıyordu)
2. [ ] `beddie-native/` klasörü: bellek ve doku kararları, oyunsuz simülatör
3. [ ] İnce doku karttaysa kabasını yüklememe, klasik motora anahtarla bağlı
4. [ ] VRAM bütçesi ve kademeli doku düşürme (6 ve 8 GB)
5. [ ] Shader sırası ve kare düzeni
6. [ ] Ayrı klasöre deneme paketi
7. [ ] 5 inceleme turu: `TUR-1.md` ... `TUR-5.md`
8. [ ] Son rapor

## Sıradaki adım
1. madde.
