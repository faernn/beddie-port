# 3.0-rebase — VODKA 0.9.2 merge haritası

Durum: `git merge FETCH_HEAD` (v0.9.2 = `695a384`) **açık**, 63 dosya çözüldü, **35 kaldı**.
Devam: her dosyanın çatışmasını çöz → `git add <dosya>` → hepsi bitince `git commit`.
İptal gerekirse: `git merge --abort` (2.1 dalı `dal-a` etkilenmez).

## Çözülenler (kaydedildi)

- **launcher/\*, scripts/\*, README, .gitignore → ours (62 dosya)**: Beddie kimliği. Tek dikkat: `launcher/tests/*.test.mjs` ours alındı — upstream'in yeni launcher testleri (varsa) ayrıca bakılır.
- **`menu/fov.rs` → kept (Beddie 1.0 özelliği)** — upstream silmiş, bizde FirstPerson FOV slider. `menu.rs` birleşiminde `mod fov;` kalmalı.
- **`script_guard.rs` → theirs**: upstream kendi versiyonunu eklemiş (aynı kavram, varsayılan açık, `script_guard_notice` + counts API). Bizim Tequila portunun görevi bitti. `run.rs`'te `enable_script_guard` çağrısı upstream imzasıyla uyumlu.
- **`stacks.rs` → theirs + bizim `sample_stacks`**: upstream `frames_of(thread, &mut Aligned)` imzasına geçti + `title_frame`/`report_title` ekledi. Bizim buffered-sampler (KEPT + `stands` diff + tracing) upstream primitives'ine (OpenThread + frames_of) adapte edilerek yeniden eklendi.
- **`lib.rs` → union**: `overlay_block` (bizim) + `frame_batch_take`, `script_report` (upstream yeni) modülleri; exportlar: `enable_frame_batch_take`, `enable_parachute_guard`, `script_guard::{enable_script_guard, script_guard_notice}`, `script_report::report_script_faults`, `stacks::{dump_stacks, dump_stacks_on_schedule, sample_stacks}`.
- **`crash.rs` handler → union**: parachute → script_guard → **frame_batch_take** (upstream'in yeni BREAKPOINT kancası) → console_insn sırası.

## Kalan 35 dosya — çözüm stratejisi

### ÇÖZÜLDÜ (merge sürüyor, `git add` edildi)
- `perf_flags.rs` → theirs (doc union)
- `pipeline/manifest.rs` → union (HITCH_STACKS + SNAPSHOT_*, KEPT_FLOOR_MB + KEPT_HOLES_CREDIT, FRAME_PACING set + PRESENT_GATE/MAX_INFLIGHT, CLEAN_EXIT + PSO_FIRST_BIND_LOCK, NEAR_THIN_OVER_BUDGET + upstream anahtar kütlesi)
- `pager.rs` → union: upstream `next_to` yapısı + Beddie pressure::state() ≥ Tight kapısı
- `cardmem.rs` → theirs + 3 Beddie kanca: `pressure::tick` (refresh_look), `may_grow` admits_growth, `may_place` Drain reddi
- `cardmem/share.rs` → temiz geldi (5-red kuralı dahil)
- `heaps.rs` → theirs (0.9.2 defer_heap/relief native, `card_short` rename; card-ahead = follow-up)
- `frame/framepace.rs` → theirs (cadence entegrasyonu; Beddie pacing'i cadence'a devretti)
- `sparse.rs` → theirs (pressure-idle native 500ms, `LARP_SPARSE_HURRY` emekli)
- `drivercache.rs` → theirs (WarmMode + WARM_MAPPED native; `warm_mapped()` gate make.rs'te aynen)
- `streamline.rs` → theirs (retain parametresi native, Beddie #4814 portu emekli)
- `allocators.rs` → theirs (Home yapısı) + Beddie `trim_idle`/`idle_caps` HOME.free()'e uyarlandı
- `shadow.rs` → theirs (#5432 prune native) + Beddie `demote_cold` taşındı
- `cardmem/placeline.rs` → theirs (pressure_level/Calm) + Beddie demote_cold bloğu
- `pipeline/created.rs` → theirs (BOM handling)
- `resource.rs` → union: upstream 3-tuple (`committed`) + Beddie `uihalf::halved`
- `descriptor/host.rs` → theirs + Beddie `ahead_range` + `bufahead::written` çağrısı + `pub(crate) type BufferCopy`
- `stall.rs` → union: upstream PlannedWait/NOTICES/`stacks_with(dump)` + Beddie `stacks_with(dump, sample)` + `SAMPLE` static
- `mouselook.rs` → theirs (TrueKeys + reclaim iyileştirmeleri native)
- `modules/d3d12x.rs` → union: upstream `card_wait_standing, notices_from` + Beddie exportlar
- `modules/placement.rs` → theirs (priority_boost testleri; audio_mmcss upstream'in birleşik testinde)
- `larp-game/settings.rs` → union: upstream Controller/PanelKey/PerfOverlay/StickCurve + Beddie RayDetail/FramePacing/MatchRefresh/BlockOverlays

### KALAN 18 dosya
| Dosya | Hunk | Strateji |
|---|---|---|
| `overlay.rs` + `perf.rs` + `advisor.rs` | ? | **en büyük iş**: upstream `larp-overlay` crate'ine bölündü; Beddie Türkçe words.rs/tr.txt + ember teması + perf.rs kartı yeni crate'e taşınır; köşeler blend alfa ile |
| `frame.rs` | 30 | upstream cadence native; Beddie frame.rs delta'ları (frame_wait, load.rs bağlantıları) tek tek |
| `host.rs` | ? | +9.780 upstream; Beddie LARP_* anahtarları + second() çağrıları (allocators::trim_idle eklendi mi kontrol) |
| `dlssfg.rs` | 13 | upstream cb6da9f (lists off-lock) native; Beddie `OwnList`/lists-off-lock delta'larını kıyasla |
| `list/thin.rs` | 6 | Beddie thin iş parçacığı işleri (threads_for 4-thread, LARP_THIN_*) |
| `mips.rs` | 2 | Beddie kept-mips |
| `pipeline/make.rs` | 4 | Beddie LARP_DRAWN_CAP/priority + drivercache warm_mapped gate |
| `settings.rs` (hle) + `menu.rs` | 2+3 | Beddie F10 sayfaları (HDR/FX, untested, controls+fov) — fov.rs modu kept |
| `mouselook.rs` | ✓ | ✓ |
| `run.rs` | 4 | Beddie çağrıları (script guard, weather, stacks köprüsü, parachute) |
| `translate/prepare.rs` | 1 | priority şerit + StallClock (2.1'den) |

## Ölçüm/karar
- Merge bitince: `cargo test -p larp-gpu --lib` (Beddie testleri carry-listesiyle), sonra oyunda F9 + `LARP_HITCH_MS=65` → 2.1 taban ile aynı sahnede kıyas
- Kazanç kriteri: hitch/1%-low daha iyi VEYA directslab+keskinlik+blend kapıları açıldıysa → **3.0** damgası

## Follow-up'ların durumu (3.0-rebase)

Tamamlananlar (dal `3.0-rebase`, commit `3a002204`):
- ✅ F10 menü: `match_refresh` (Screen), `ray_detail` (Detail), `block_overlays` (Overlays) satırları eklendi; `frame_pacing` zaten vardı. Merge'in çift `frame_pacing` tanımı silindi.
- ✅ `list/thin.rs`: `asked_on` (deferred lists default OFF), `mod slow` + `slow::prefer_slow`, `threads_for` 4P+4E=4, `load::waited_for_lists` uygulandı. (SHADING_RATE: upstream thin.rs'te karşılık yok — op tablosu yeniden yazıldı; gerekirse ayrı iş.)
- ✅ `pipeline/make.rs`: `LARP_LEAVE_OUT` build()'e geri bağlandı (`left_out`).
- ✅ Tüm test failure'ları giderildi: larp-gpu 2823/2823, larp-hle 922/922, larp-game 107/107, larp-loader 65/65.

Kalanlar:
- `larp-gpu/overlay`: Beddie Türkçe words.rs/tr.txt + ember teması yeni `larp-overlay` crate'ine taşınacak; `fov.rs` F10 slider'ı yeni menu sistemine uyarlacak
- `bufahead.rs` + `descriptor/host.rs` `ahead_range` çağrısı: upstream `submitahead` ile entegre edilecek
- `heaps.rs` `card_ahead`×pressure: upstream `should_prefill_upload` Card'exclusive'unu Beddie ölçümüyle tekrar değerlendir
- `cardmem.rs` `pressure_floor_capped`/`over_budget_floor`: upstream `kept_budget` sistemiyle birleştir
- Oyunda ölçüm: 2.1 taban vs 3.0-rebase aynı sahnede (karar: 3.0 damgası)
