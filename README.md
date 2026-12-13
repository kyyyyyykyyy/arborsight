<div align="center">

<!-- Animated Header Banner (Full-Bleed Emerald Gradient) -->
<img src="https://capsule-render.vercel.app/api?type=waving&color=0:064e3b,50:059669,100:10b981&height=230&section=header&text=ArborSight-GeoAI&fontSize=54&fontColor=ffffff&fontAlignY=36&desc=Spatial%20Remote%20Sensing%20%7C%20Computer%20Vision%20%7C%20Plantation%20Analytics&descSize=16&descAlignY=58&animation=twinkling" width="100%" alt="ArborSight-GeoAI Animated Header" />

<!-- Animated Multi-Line Typing Tagline -->
<a href="https://github.com/kyyyyyykyyy/arborsight">
  <img src="https://readme-typing-svg.demolab.com?font=JetBrains+Mono&weight=600&size=18&duration=3000&pause=900&color=10B981&center=true&vCenter=true&multiline=false&width=860&height=45&lines=Geospatial+Intelligence+for+Plantation+Monitoring;Rust-Powered+Data+Processing+%26+Computer+Vision+Pipeline;From+Gigapixel+Raster+Tiles+to+Actionable+Field+Reports;Modular+GeoAI+Architecture+with+Burn+%2B+WGPU+%2B+Apache+Parquet" alt="ArborSight Animated Tagline" />
</a>

<br/>

<!-- Primary Badges -->
<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-DEA584?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Language" />
  <img src="https://img.shields.io/badge/Domain-GeoAI-0F766E?style=for-the-badge&logo=leaflet&logoColor=white" alt="GeoAI" />
  <img src="https://img.shields.io/badge/Computer_Vision-Research_Prototype-2563EB?style=for-the-badge&logo=opencv&logoColor=white" alt="Computer Vision" />
  <img src="https://img.shields.io/badge/Status-Active_Development-F59E0B?style=for-the-badge&logo=githubactions&logoColor=white" alt="Active Development" />
</p>

<!-- Secondary Technical Badges -->
<p align="center">
  <img src="https://img.shields.io/badge/GPU_Backend-WGPU_%2F_Burn-7C3AED?style=flat-square" alt="WGPU and Burn" />
  <img src="https://img.shields.io/badge/Geospatial-GeoTIFF_%7C_GeoJSON-059669?style=flat-square" alt="Geospatial Formats" />
  <img src="https://img.shields.io/badge/Data_Engine-Apache_Arrow_%2F_Parquet-0284C7?style=flat-square" alt="Arrow and Parquet" />
  <img src="https://img.shields.io/badge/Security-Validation_First-0F766E?style=flat-square" alt="Security Validation First" />
  <img src="https://img.shields.io/badge/License-MIT-EAB308?style=flat-square" alt="MIT License" />
</p>

<p align="center">
  <strong>Rust-based spatial remote-sensing and computer-vision project for plantation monitoring.</strong>
</p>

<p align="center">
  <a href="#-ringkasan-proyek">Overview</a> •
  <a href="#-arsitektur-sistem">Architecture</a> •
  <a href="#-modul-dan-struktur-workspace">Workspace</a> •
  <a href="#-instalasi">Installation</a> •
  <a href="#-panduan-cli">CLI Guide</a> •
  <a href="#-keamanan-dan-privasi">Security</a> •
  <a href="#-pengembang">Developer</a>
</p>

</div>

---

> **Status Dokumentasi:** README ini merupakan dokumentasi pengembangan berdasarkan rancangan dan informasi proyek yang tersedia. Nama modul, berkas keluaran, subcommand, dan angka eksperimen di bawah harus dicocokkan dengan implementasi aktual repositori sebelum dipakai sebagai bukti bahwa seluruh fitur telah berjalan. README tidak menggantikan pengujian perangkat lunak, audit keamanan, validasi agronomi, ataupun validasi lapangan.

---

## 📚 Daftar Isi

- [🌱 Ringkasan Proyek](#-ringkasan-proyek)
- [🎯 Tujuan dan Ruang Lingkup](#-tujuan-dan-ruang-lingkup)
- [🧭 Prinsip Desain](#-prinsip-desain)
- [✨ Fitur Utama](#-fitur-utama)
- [🏗️ Arsitektur Sistem](#️-arsitektur-sistem)
- [🔄 Alur Pemrosesan End-to-End](#-alur-pemrosesan-end-to-end)
- [📦 Modul dan Struktur Workspace](#-modul-dan-struktur-workspace)
- [🌴 Landasan Geospasial dan Agronomi](#-landasan-geospasial-dan-agronomi)
- [🧠 Pipeline Computer Vision dan Deep Learning](#-pipeline-computer-vision-dan-deep-learning)
- [🗂️ Manajemen Dataset](#️-manajemen-dataset)
- [🗺️ Format Input dan Output](#️-format-input-dan-output)
- [🛠️ Tech Stack](#️-tech-stack)
- [💻 Persyaratan Sistem](#-persyaratan-sistem)
- [⚙️ Instalasi](#️-instalasi)
- [🔧 Konfigurasi](#-konfigurasi)
- [🚀 Panduan CLI](#-panduan-cli)
- [🧪 Contoh Workflow](#-contoh-workflow)
- [📊 Evaluasi Model dan Benchmark](#-evaluasi-model-dan-benchmark)
- [🔐 Keamanan dan Privasi](#-keamanan-dan-privasi)
- [🧪 Pengujian dan Quality Gate](#-pengujian-dan-quality-gate)
- [📈 Monitoring, Logging, dan Troubleshooting](#-monitoring-logging-dan-troubleshooting)
- [⚖️ Keterbatasan Sistem](#️-keterbatasan-sistem)
- [🗺️ Roadmap](#️-roadmap)
- [🤝 Kontribusi](#-kontribusi)
- [📜 Lisensi dan Atribusi Data](#-lisensi-dan-atribusi-data)
- [📚 Referensi Teknis](#-referensi-teknis)
- [👨‍💻 Pengembang](#-pengembang)

---

## 🌱 Ringkasan Proyek

**ArborSight-GeoAI** adalah rancangan sistem **Geospatial Artificial Intelligence (GeoAI)** untuk membantu proses pemantauan perkebunan melalui kombinasi pengolahan citra, analisis spasial, dan pembelajaran mesin. Sistem diarahkan untuk mengolah citra udara atau citra penginderaan jauh, mengidentifikasi kandidat tajuk tanaman, mengelompokkan kondisi visual tanaman, melakukan analisis spasial terhadap hasil deteksi, serta menyajikan keluaran yang dapat diperiksa kembali oleh analis atau tim lapangan.

Proyek ini menggunakan **Rust** sebagai bahasa utama pada rancangan *pipeline*. Ekosistem yang direncanakan mencakup **Burn** untuk model pembelajaran mesin, **WGPU** untuk *backend* komputasi GPU lintas platform, **Apache Arrow / Parquet** untuk penyimpanan data terstruktur, serta format geospasial seperti **GeoTIFF** dan **GeoJSON** untuk pertukaran data dengan perangkat lunak GIS.

> **Catatan Agronomi:** ArborSight tidak dimaksudkan untuk menggantikan pemeriksaan agronomis di lapangan. Hasil model merupakan indikasi berbasis data citra, bukan diagnosis penyakit yang berdiri sendiri. Temuan seperti stres tajuk, pokok mati, titik kosong, atau klaster anomali tetap perlu ditinjau melalui inspeksi lapangan dan sumber data yang sesuai.

### Identitas Singkat

| Atribut | Keterangan |
| :--- | :--- |
| **Nama Proyek** | ArborSight-GeoAI |
| **Domain** | GeoAI, Remote Sensing, Computer Vision, Plantation Analytics |
| **Bahasa Utama** | Rust (Cargo Multi-Crate Workspace) |
| **Pendekatan** | Modular Pipeline dan Streaming Tile Processing |
| **Area Penggunaan** | Audit Spasial dan Pemantauan Perkebunan |
| **Status** | Research / Development Prototype |
| **Pengembang** | Muhamad Adzky Maulana |
| **Repositori** | [`kyyyyyykyyy/arborsight`](https://github.com/kyyyyyykyyy/arborsight) |

### Apa yang Ingin Diselesaikan?

Pekerjaan pemantauan perkebunan melibatkan banyak citra, koordinat, catatan inspeksi, dan rekap blok. Jika seluruh proses dikerjakan secara manual, analis perlu mengulang pekerjaan seperti memeriksa citra, menandai objek, menghitung populasi, mencatat lokasi anomali, dan menyiapkan laporan.

ArborSight dirancang untuk merapikan alur tersebut menjadi *pipeline* yang dapat diulang dan diaudit dengan keterlacakan (*traceability*) antar-tahap:

1. **Data Masukan** — Dari mana citra dan label diperoleh beserta integritas checksum-nya.
2. **Pemrosesan** — Bagaimana citra dipotong menjadi *tile*, dinormalisasi, dan dianalisis.
3. **Hasil Model** — Prediksi kelas, skor *confidence*, dan informasi fitur pendukung.
4. **Analisis Spasial** — Bagaimana hasil deteksi dikaitkan dengan posisi geografis dan struktur grid tanam.
5. **Keluaran** — Berkas peta interaktif, tabel lapangan, dan ringkasan blok yang dapat diverifikasi.

---

## 🎯 Tujuan dan Ruang Lingkup

### Tujuan Utama
* Menyediakan *pipeline* pemrosesan citra perkebunan yang modular dan terstruktur.
* Membantu mengidentifikasi kandidat posisi tanaman dan kondisi visual tajuk.
* Membantu menghitung populasi tanaman pada area yang memiliki batas blok dan georeferensi memadai.
* Menyajikan kandidat titik kosong berdasarkan pola tanam dan toleransi jarak yang dapat dikonfigurasi.
* Menyajikan distribusi spasial anomali agar inspeksi lapangan dapat diprioritaskan.
* Menghasilkan keluaran terstruktur yang kompatibel dengan perangkat lunak GIS standar.
* Menerapkan praktik keamanan berlapis untuk citra, koordinat, dataset, artefak model, dan kredensial.

### Di Dalam Ruang Lingkup (*In-Scope*)
* Pembacaan citra raster yang didukung oleh implementasi (`GeoTIFF`, `PNG`, `JPEG`).
* Pemotongan citra besar menjadi *tile* dengan ukuran dan *overlap* terkonfigurasi.
* Deteksi atau estimasi kandidat tajuk tanaman.
* Klasifikasi kondisi visual berdasarkan model yang telah dilatih.
* Perhitungan indeks visual berbasis kanal RGB apabila input memenuhi prasyaratnya.
* Pengindeksan objek spasial (*R-Tree*) untuk mempercepat pencarian tetangga terdekat.
* Analisis pola tanam dan kandidat titik kosong berdasarkan parameter lapangan.
* Klasterisasi lokasi anomali untuk pemetaan hotspot.
* Ekspor hasil ke format `GeoJSON`, `CSV`, `JSON`, dan peta web `HTML`.

### Di Luar Ruang Lingkup (*Out-of-Scope*)
* Menjamin diagnosis *Ganoderma boninense* hanya dari foto RGB.
* Menggantikan pengujian laboratorium atau pemeriksaan ahli agronomi di lapangan.
* Menjamin angka produksi Tandan Buah Segar (TBS) atau proyeksi hasil panen.
* Menetapkan rekomendasi pestisida, dosis, atau tindakan kimia secara otomatis.
* Menjamin jumlah pohon absolut hanya dari citra tanpa validasi batas blok, resolusi, dan kondisi kanopi.
* Menjamin akurasi yang identik pada semua kebun, musim, kamera, sensor, dan kondisi pencahayaan.
* Mengklaim keamanan absolut atau bebas dari seluruh kerentanan perangkat lunak maupun perangkat keras.

---

## 🧭 Prinsip Desain

1. **Reproducibility** — Setiap eksperimen menyimpan konfigurasi, versi kode, versi dataset, pembagian data, parameter pelatihan, dan informasi perangkat keras agar hasil dapat direplikasi dan dibandingkan secara ilmiah.
2. **Modularitas** — Pemrosesan data, geometri raster, inferensi model, analisis spasial, dan ekspor dipisahkan ke dalam *crate* dengan batas tanggung jawab yang tegas.
3. **Fail Safely** — Jika citra tidak memiliki georeferensi, sistem tidak mengarang koordinat GPS. Jika CRS tidak diketahui, operasi koordinat dunia dihentikan atau dialihkan ke mode grid lokal berlabel eksplisit. Jika bobot model rusak atau tidak cocok, proses berhenti dengan pesan error yang jelas.
4. **Explicit Configuration** — Nilai seperti jarak tanam, orientasi barisan, luas blok, ambang *confidence*, ukuran *tile*, *overlap*, dan batas memori dibaca dari berkas konfigurasi, bukan ditanamkan sebagai konstanta kaku.
5. **Human Review** — Hasil otomatis disajikan sebagai kandidat atau indikasi awal. Keputusan operasional lapangan tetap berada di tangan petugas berwenang.
6. **Security by Design** — Kredensial dipisahkan dari kode sumber, ekstraksi arsip dilindungi dari *path traversal*, input besar dibatasi alokasi memorinya, dan ekspor koordinat sensitif dapat dikendalikan.

---

## ✨ Fitur Utama

| Area | Kapabilitas yang Dirancang | Catatan Validasi |
| :--- | :--- | :--- |
| **Dataset Ingestion** | Mengambil dari API atau membaca arsip dataset lokal | Perlu validasi lisensi, checksum SHA-256, dan struktur arsip |
| **Image Tiling** | Memecah raster besar menjadi *tile* dengan kontrol RAM | Perlu uji batas *tile* dan rasio *overlap* |
| **Computer Vision** | Deteksi kandidat tajuk & klasifikasi kondisi visual | Perlu anotasi domain dan evaluasi terpisah |
| **Spectral Features** | Menghitung indeks RGB seperti `ExG` dan `VARI` | Merupakan fitur visual, bukan pengukuran klorofil langsung |
| **Spatial Index** | Pencarian tetangga cepat menggunakan **R-Tree** | R-Tree mempercepat kueri spasial, bukan pembentuk grid tanam |
| **Planting Grid** | Evaluasi posisi pohon terhadap pola tanam *Mata Lima* | Memerlukan batas blok, arah barisan, dan jarak tanam lokal |
| **Hotspot Analysis** | Pengelompokan titik anomali spasial | Klaster menunjukkan kedekatan titik, bukan bukti arah penyebaran |
| **GIS & Web Export** | Ekspor `GeoJSON`, `CSV`, `JSON`, dan peta interaktif `HTML` | CRS, metadata, dan privasi koordinat wajib diperiksa |
| **GPU Compute** | Akselerasi lintas platform via **Burn / WGPU** | Kompatibilitas driver dan *fallback* CPU harus diuji |

### Kategori Kondisi Visual

| Label | Makna Operasional yang Disarankan | Batas Interpretasi |
| :--- | :--- | :--- |
| 🟢 **Healthy** | Tajuk tampak relatif normal pada citra | Tidak membuktikan tanaman bebas patogen laten |
| 🟡 **Early Stress** | Terdapat perubahan visual warna/kerapatan yang patut ditinjau | Penyebab bisa beragam (hara, air, pencahayaan) |
| 🟠 **Pest or Fungus** | Gejala visual konsisten dengan gangguan hama atau jamur | Tidak boleh diperlakukan sebagai diagnosis spesies patogen |
| 🔴 **Dead Standing** | Kandidat pokok mati atau tajuk mengalami kerusakan berat | Memerlukan konfirmasi fisik tim lapangan |

---

<div align="center">
  <img src="https://capsule-render.vercel.app/api?type=rect&color=0:064e3b,50:10b981,100:064e3b&height=3&width=100%" alt="Section Divider" />
</div>

## 🏗️ Arsitektur Sistem

Arsitektur tingkat tinggi dibagi menjadi empat lapisan pemrosesan utama untuk menjaga pemisahan tanggung jawab (*separation of concerns*):

```mermaid
flowchart TD
    A["Dataset / Citra Kebun"] --> B["Validasi Input & Metadata"]
    B --> C["Ingesti & Sanitasi (kaggle-ingestor)"]
    C --> D["Tile Raster & Transformasi Koordinat (geo-tiler)"]
    D --> E["Ekstraksi Fitur Citra & Spektral (spectral-math)"]
    E --> F["Deteksi Kandidat Tajuk (CenterNet)"]
    F --> G["Klasifikasi Kondisi Visual (ConvNeXt-Nano Fusion)"]
    G --> H["Analisis Spasial R-Tree & K-Means (spatial-analytics)"]
    H --> I["Validasi & Quality Check"]
    I --> J["Ekspor GeoJSON / CSV / JSON / HTML (geo-exporter)"]
    J --> K["Peninjauan Analis & Tim Lapangan"]
```

### Lapisan 1 — Ingesti dan Manajemen Data
* Memeriksa format berkas berdasarkan struktur isi (*magic bytes*), bukan sekadar ekstensi nama file.
* Membatasi ukuran arsip, jumlah entri, dan mencegah penulisan file keluar dari direktori kerja (*Anti Zip-Slip*).
* Merekam sumber dataset, waktu unduhan, lisensi, dan nilai *checksum* SHA-256 ke dalam manifest terstruktur.

### Lapisan 2 — Pelatihan dan Manajemen Model
* Memisahkan data latih, validasi, dan pengujian untuk mencegah kebocoran data (*data leakage*) antar-*tile*.
* Menyimpan konfigurasi eksperimen, metrik per kelas, kurva evaluasi, dan *confusion matrix*.
* Menyimpan bobot terlatih dalam format **SafeTensors** disertai verifikasi dimensi tensor.

### Lapisan 3 — Inferensi dan Analisis Spasial
* Memastikan informasi *Coordinate Reference System* (CRS) tersedia sebelum mengekspor koordinat geografis.
* Mengelola area *overlap* antar-*tile* dan menggabungkan deteksi ganda menggunakan *Non-Maximum Suppression* (NMS).
* Memisahkan hasil prediksi jaringan saraf dari kalkulasi geometris pola tanam dan klasterisasi.

### Lapisan 4 — Ekspor dan Visualisasi
* Menyertakan metadata proses (ID blok, waktu pemrosesan, versi aplikasi, dan jumlah objek) pada setiap berkas keluaran.
* Menyediakan opsi penyamaran koordinat (*geo-obfuscation*) untuk melindungi lokasi sensitif perkebunan.
* Menghasilkan peta interaktif HTML mandiri tanpa menyisipkan token atau kredensial rahasia.

---

## 🔄 Alur Pemrosesan End-to-End

1. **Tahap 1 — Penyiapan & Validasi Data:** Sistem memeriksa format, ukuran, metadata, serta hak penggunaan dataset atau citra masukan sebelum masuk ke tahap komputasi berat.
2. **Tahap 2 — Validasi Georeferensi:** Untuk berkas `GeoTIFF`, sistem membaca parameter transformasi *affine* dan CRS raster. Untuk berkas `PNG`/`JPEG` biasa tanpa koordinat dunia, sistem menjalankannya dalam mode grid lokal eksplisit.
3. **Tahap 3 — Pemotongan Tile (*Streaming Tiling*):** Citra beresolusi tinggi dipecah menjadi potongan berukuran terkontrol dengan rasio *overlap* tertentu agar tajuk di tepi *tile* tidak terpotong.
4. **Tahap 4 — Deteksi Kandidat Tajuk:** Detektor memprediksi titik pusat dan ukuran tajuk beserta skor *confidence*, lalu menggabungkan kandidat duplikat di area *overlap*.
5. **Tahap 5 — Klasifikasi Kondisi Visual:** Potongan tajuk dinormalisasi dan dipadukan dengan fitur indeks spektral RGB untuk menentukan kategori kesehatan tanaman.
6. **Tahap 6 — Analisis Spasial:** Koordinat pohon diproyeksikan untuk menghitung populasi (*Stand Per Hectare*), mengidentifikasi kandidat titik kosong pada pola tanam *Mata Lima*, dan mengelompokkan *hotspot* anomali.
7. **Tahap 7 — Quality Check:** Sistem memverifikasi rentang koordinat, jumlah objek, nilai non-finit (`NaN`/`Inf`), dan mencatat peringatan jika ditemukan anomali data.
8. **Tahap 8 — Ekspor & Peninjauan:** Hasil diekspor ke berkas GIS/laporan lapangan untuk ditinjau oleh analis dan mandor sebelum tindakan operasional diambil.

---

## 📦 Modul dan Struktur Workspace

Proyek ini disusun sebagai **Cargo Multi-Crate Workspace** agar setiap subsistem terisolasi dan mudah dipelihara:

```text
arborsight/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── SECURITY.md
├── LICENSE
├── arborsight.toml
├── .env.example
├── .gitignore
├── deny.toml
├── crates/
│   ├── arborsight-core/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── config.rs
│   │       ├── error.rs
│   │       ├── geo.rs
│   │       └── plantation.rs
│   ├── kaggle-ingestor/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs
│   │       ├── packer.rs
│   │       └── sanitizer.rs
│   ├── geo-tiler/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── affine.rs
│   │       └── tiler.rs
│   ├── spectral-math/
│   │   └── src/
│   │       └── lib.rs
│   ├── vision-engine/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── backend.rs
│   │       ├── pipeline.rs
│   │       ├── trainer.rs
│   │       ├── weights.rs
│   │       └── models/
│   │           ├── centernet.rs
│   │           └── convnext_fusion.rs
│   ├── spatial-analytics/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── planting_grid.rs
│   │       └── outbreak.rs
│   ├── geo-exporter/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── geojson.rs
│   │       ├── csv_report.rs
│   │       ├── summary_json.rs
│   │       └── web_map.rs
│   └── arborsight-cli/
│       └── src/
│           └── main.rs
├── data/
│   ├── raw/
│   ├── interim/
│   └── processed/
├── models/
│   └── README.md
├── tests/
│   ├── fixtures/
│   └── integration/
├── outputs/
│   ├── training/
│   └── analysis/
└── docs/
    ├── data-dictionary.md
    ├── model-card.md
    └── experiment-protocol.md
```

### Tanggung Jawab & Batasan Antar-Modul

| Modul Crate | Tanggung Jawab Utama | Batas Tanggung Jawab |
| :--- | :--- | :--- |
| `arborsight-core` | Tipe data inti, parser konfigurasi, manajemen error, dan entitas perkebunan | Tidak menjalankan komputasi tensor atau inferensi |
| `kaggle-ingestor` | Mengunduh/membaca arsip dataset, sanitasi path, dan pengemasan ke Parquet | Tidak menilai validitas agronomi label |
| `geo-tiler` | Pembacaan raster, pemotongan *tile* hemat RAM, dan transformasi geometri *affine* | Tidak mengklasifikasikan kesehatan tanaman |
| `spectral-math` | Kalkulasi indeks vegetasi berbasis kanal RGB (`ExG`, `VARI`, rasio hijau) | Tidak menyimpulkan diagnosis patogen |
| `vision-engine` | Deteksi tajuk, klasifikasi multimodal, pelatihan GPU, dan serialisasi SafeTensors | Tidak menetapkan rekomendasi tindakan lapangan |
| `spatial-analytics` | Evaluasi grid tanam *Mata Lima*, indeks R-Tree, dan klasterisasi K-Means | Tidak mengubah koordinat tanpa informasi CRS valid |
| `geo-exporter` | Ekspor laporan `GeoJSON`, `CSV`, `JSON`, dan peta web interaktif `HTML` | Tidak menghapus metadata wajib tanpa aturan eksplisit |
| `arborsight-cli` | Antarmuka baris perintah (*CLI*) untuk pengguna dan otomatisasi | Tidak menyimpan token atau kredensial pada argumen CLI |

---

<div align="center">
  <img src="https://capsule-render.vercel.app/api?type=rect&color=0:064e3b,50:10b981,100:064e3b&height=3&width=100%" alt="Section Divider" />
</div>

## 🌴 Landasan Geospasial dan Agronomi

### 1. Stand Per Hectare (SPH)
*Stand Per Hectare* (SPH) mengukur kerapatan populasi pokok hidup per satuan luas lahan:

$$SPH = \frac{N}{A}$$

* $SPH$: Kerapatan populasi tanaman (pokok/Ha).
* $N$: Jumlah pokok hidup yang terhitung di dalam batas area analisis.
* $A$: Luas area analisis dalam satuan hektare ($\text{Ha}$).

> Kisaran **136–143 pokok/Ha** dengan jarak tanam **9,0–9,2 meter** pada pola segitiga sama sisi (*Mata Lima*) merupakan referensi umum budidaya kelapa sawit, namun nilai target akhir wajib disesuaikan melalui konfigurasi berdasarkan varietas, topografi lahan, dan standar agronomi lokasi setempat.

### 2. Pola Tanam Mata Lima & Indeks Spasial R-Tree
Pola *Mata Lima* membentuk susunan segitiga sama sisi dengan jarak antar-baris sebesar $d \times \sin(60^\circ) \approx 0.866 \cdot d$. Struktur **R-Tree** (`rstar`) digunakan sebagai indeks spasial untuk mempercepat pencarian tetangga terdekat di sekitar titik kisi teoritis, sehingga kandidat titik kosong (*empty spots*) dapat ditemukan dalam waktu logaritmik tanpa membandingkan setiap pasangan titik secara kuadratik.

### 3. Koordinat GeoTIFF & Transformasi Affine
Pemetaan koordinat piksel $(\text{col}, \text{row})$ ke sistem koordinat raster $(X, Y)$ menggunakan matriks transformasi *affine* 6-parameter standar GDAL/GeoTIFF:

$$X = GT_0 + \text{col} \cdot GT_1 + \text{row} \cdot GT_2$$

$$Y = GT_3 + \text{col} \cdot GT_4 + \text{row} \cdot GT_5$$

* Apabila CRS raster menggunakan sistem proyeksi meter (misalnya UTM), konversi ke derajat geografis WGS84 (`longitude`, `latitude`) dilakukan dengan mempertimbangkan faktor skala meter-ke-derajat atau transformasi proyeksi yang sesuai.

### 4. Indeks Vegetasi Berbasis RGB
Sistem mengekstraksi fitur visual tambahan dari kanal warna merah ($R$), hijau ($G$), dan biru ($B$) yang telah dinormalisasi ke rentang $[0, 1]$:

$$\text{ExG} = 2G - R - B$$

$$\text{VARI} = \frac{G - R}{G + R - B + \epsilon}$$

* Penambahan konstanta kecil $\epsilon$ mencegah pembagian dengan nol. Indeks berbasis RGB dipengaruhi oleh pencahayaan matahari, *white balance* kamera, dan bayangan kanopi sehingga digunakan sebagai fitur pendukung klasifikasi visual, bukan pengganti sensor multispektral/hiperspektral.

### 5. Klasterisasi Hotspot Spasial
Pengelompokan titik anomali menggunakan **K-Means Spatial Clustering** merangkum konsentrasi geografis pokok yang terindikasi sakit atau mati tegak. Hasil klaster berfungsi untuk memprioritaskan rute inspeksi mandor di lapangan dan bukan merupakan pembuktian epidemiologis atas arah penularan penyakit.

---

## 🧠 Pipeline Computer Vision dan Deep Learning

1. **Pemeriksaan & Normalisasi Citra:** Memvalidasi dimensi raster, jumlah kanal, tipe piksel, rentang nilai, serta menerapkan normalisasi kanal RGB standar sebelum masuk ke jaringan saraf.
2. **Sliding-Window Image Tiling:** Citra besar dibagi menjadi *tile* dengan ukuran dan rasio *overlap* terkonfigurasi agar konsumsi memori tetap stabil pada citra beresolusi tinggi.
3. **Deteksi Tajuk & Deduplikasi (NMS):** Menggunakan arsitektur detektor pusat tajuk (**CenterNet**) atau detektor puncak kanopi cadangan (*spectral canopy peak detector*) yang diikuti *Non-Maximum Suppression* (NMS) berbasis jarak minimum antar-pokok untuk menghilangkan deteksi ganda di area *overlap*.
4. **Klasifikasi Multimodal (ConvNeXt-Nano + Spectral Gate):** Fitur spasial dari *backbone* **ConvNeXt-Nano** digabungkan dengan vektor statistik spektral (rata-rata indeks, standar deviasi, *greenness ratio*, dan fraksi piksel stres) untuk mengklasifikasikan kondisi setiap tajuk.
5. **Strategi Pelatihan & Penyimpanan Bobot:** Mendukung pembagian data latih/uji, penjadwalan *Cosine Annealing Learning Rate*, pemantauan *generalization gap* untuk mencegah *overfitting*, serta penyimpanan bobot dalam format **SafeTensors**.

Contoh struktur metadata pendamping artefak model (`model_metadata.json`):

```json
{
  "model_name": "convnext_spectral_candidate",
  "model_version": "0.1.0",
  "architecture": "ConvNeXt-Nano + Spectral Gate Fusion",
  "input_channels": 3,
  "input_resolution": 128,
  "class_names": [
    "Healthy",
    "Early Stress",
    "Pest or Fungus",
    "Dead Standing"
  ],
  "dataset_version": "record-the-real-dataset-version",
  "training_config": "arborsight.toml",
  "evaluation_report": "outputs/training/training_curves.html"
}
```

---

## 🗂️ Manajemen Dataset

### Catatan Domain Dataset
Pada tahap pengembangan dan pengujian *pipeline*, dataset publik seperti `abdallahalidev/plantvillage-dataset` dapat digunakan untuk menguji alur ingesti Parquet, pelatihan GPU, dan konvergensi arsitektur klasifikasi. Namun, **citra daun jarak dekat (*close-up leaf*) tidak otomatis mewakili citra tajuk kelapa sawit dari udara**. Untuk penerapan operasional pada perkebunan sawit, model wajib dilatih ulang dan divalidasi menggunakan dataset citra *orthomosaic* drone/satelit domain perkebunan yang telah dianotasi.

### Skema Manifest Dataset

| Field | Deskripsi |
| :--- | :--- |
| `dataset_slug` | Identitas unik atau sumber dataset |
| `source_zip_sha256` | *Checksum* SHA-256 berkas arsip mentah |
| `packed_parquet_sha256` | *Checksum* SHA-256 berkas Apache Parquet hasil pengemasan |
| `total_valid_images` | Jumlah sampel citra yang lolos validasi |
| `skipped_entries` | Jumlah berkas korup atau tidak valid yang dilewati |
| `target_resolution` | Resolusi piksel seragam hasil prapemrosesan |
| `classes` | Daftar label kelas yang terekam pada dataset |
| `created_at` | Stempel waktu UTC pembuatan manifest |

---

## 🗺️ Format Input dan Output

### Format Input yang Didukung

| Format | Ekstensi | Kegunaan & Catatan Teknis |
| :--- | :--- | :--- |
| **GeoTIFF** | `.tif`, `.tiff` | Citra *orthomosaic* georeferensi; membaca tag `ModelTiepoint` & `ModelPixelScale` |
| **PNG / JPEG** | `.png`, `.jpg`, `.jpeg` | Citra uji lokal; tidak membawa koordinat GPS bawaan sehingga memakai grid lokal |
| **ZIP Archive** | `.zip` | Paket dataset lokal; diekstrak dengan validasi *Anti Zip-Slip* dan batas ukuran |
| **Apache Parquet** | `.parquet` | Dataset kolumnar terstruktur untuk pelatihan model berkecepatan tinggi |

### Format Output yang Dihasilkan

| Nama Berkas | Format | Kegunaan Utama |
| :--- | :--- | :--- |
| `plantation_map.html` | HTML5 + Leaflet | Peta satelit interaktif mandiri dengan filter layer kesehatan & popup koordinat GPS |
| `plantation_census.geojson` | GeoJSON (RFC 7946) | Layer vektor titik pohon, titik sisip, & poligon *hotspot* untuk **QGIS / ArcGIS** |
| `field_tasks_mandor.csv` | CSV | Daftar koordinat GPS dan prioritas tindakan lapangan bagi mandor kebun |
| `block_summary.json` | JSON | Rekap statistik agronomi blok (luas area, SPH aktual vs target, jumlah pohon sakit) |
| `training_curves.html` | HTML5 | Grafik evaluasi *Train vs Test Loss* dan akurasi pelatihan model per *epoch* |

Contoh struktur fitur pada `plantation_census.geojson`:

```json
{
  "type": "Feature",
  "properties": {
    "tree_id": "A01-T0001",
    "health_label": "Early Stress",
    "confidence": 0.88,
    "spectral_index": 0.164,
    "review_status": "pending"
  },
  "geometry": {
    "type": "Point",
    "coordinates": [
      99.188800,
      2.967200
    ]
  }
}
```

---

<div align="center">
  <img src="https://capsule-render.vercel.app/api?type=rect&color=0:064e3b,50:10b981,100:064e3b&height=3&width=100%" alt="Section Divider" />
</div>

## 🛠️ Tech Stack

| Lapisan Sistem | Teknologi / Library | Peran dalam Arsitektur |
| :--- | :--- | :--- |
| **Bahasa Pemrograman** | **Rust (Edition 2021)** | Eksekusi *native* berkecepatan tinggi, keamanan memori tanpa *Garbage Collector* |
| **Deep Learning Framework** | **Burn (`burn`, `burn-autodiff`)** | Pembangunan arsitektur jaringan saraf, *autodiff*, dan siklus pelatihan model |
| **Komputasi GPU** | **WGPU (`burn-wgpu`)** | Akselerasi komputasi GPU lintas API grafis (Vulkan, DirectX 12, Metal) |
| **Format Bobot Model** | **SafeTensors (`safetensors`)** | Serialisasi dan pemuatan tensor bobot yang aman serta cepat |
| **Penyimpanan Data** | **Apache Arrow & Parquet** | Representasi kolumnar terkompresi untuk pemuatan dataset berskala besar |
| **Pengindeksan Spasial** | **R-Tree (`rstar`)** | Kueri tetangga terdekat dan evaluasi pola tanam *Mata Lima* |
| **Pengolahan Citra** | **Image (`image`)** | Decoding raster, *cropping*, *resizing*, dan manipulasi piksel |
| **CLI & Async Runtime** | **Clap v4 + Tokio + Tracing** | Antarmuka baris perintah, unduhan dataset asinkron, dan *structured logging* |
| **Visualisasi Peta Web** | **Leaflet.js + Esri World Imagery** | Tampilan citra satelit interaktif tanpa ketergantungan API key berbayar |

---

## 💻 Persyaratan Sistem

### Perangkat Lunak
* **Rust Toolchain (`rustup`, `rustc`, `cargo`)** versi `1.80+` yang kompatibel dengan `Cargo.toml` dan `Cargo.lock`.
* **Git** untuk kloning dan pengelolaan versi repositori.
* **C++ Build Tools / Linker:**
  * **Windows 10/11 (64-bit):** Visual Studio Build Tools 2022 dengan *workload* **"Desktop development with C++"**.
  * **Linux (Ubuntu/Debian):** Paket `build-essential`, `pkg-config`, dan `libssl-dev`.
* **Driver Grafis Terbaru:** Mendukung **Vulkan** atau **DirectX 12** (Windows) / **Vulkan** (Linux) agar backend `WGPU` dapat mengakses GPU secara optimal.
* **Browser Modern & QGIS (Opsional):** Untuk membuka peta interaktif `.html` dan lapisan vektor `.geojson`.

### Perangkat Keras
* **CPU:** Prosesor multi-core modern (x86_64 / ARM64) untuk *tiling*, parsing Parquet, dan *fallback* komputasi.
* **RAM:** Minimal **8 GB** (disarankan **16 GB+** untuk pemrosesan peta *orthomosaic* resolusi tinggi).
* **GPU:** Kartu grafis diskrit (misalnya NVIDIA GeForce RTX / AMD Radeon) atau GPU terintegrasi yang mendukung WGPU untuk akselerasi pelatihan dan inferensi.

---

## ⚙️ Instalasi

### 1. Kloning Repositori
```bash
git clone [https://github.com/kyyyyyykyyy/arborsight.git](https://github.com/kyyyyyykyyy/arborsight.git)
cd arborsight
```

### 2. Verifikasi Toolchain & Metadata Workspace
```bash
rustc --version
cargo --version
cargo metadata --no-deps --format-version 1
```

### 3. Unduh Dependensi & Kompilasi Release
```bash
cargo fetch --locked
cargo build --workspace --release --locked
```

### 4. Pemeriksaan Kualitas Kode (Lint & Test)
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
```

---

## 🔧 Konfigurasi

### 1. Berkas Environment (`.env`)
Salin `.env.example` menjadi `.env` pada mesin lokal Anda (jangan pernah melakukan *commit* berkas `.env` yang berisi token asli ke Git):

```env
# Salin berkas ini menjadi .env dan isi pada mesin lokal Anda
KAGGLE_API_TOKEN=masukkan_token_kaggle_anda_di_sini
ARBORSIGHT_GPU_PREFERENCE=discrete
ARBORSIGHT_MAX_RAM_MB=8192
RUST_LOG=info
```

### 2. Konfigurasi Aplikasi (`arborsight.toml`)
```toml
[application]
name = "ArborSight-GeoAI"
log_level = "info"

[tiling]
tile_size = 512
overlap_ratio = 0.15

[model]
confidence_threshold = 0.50
crop_resolution = 128
max_generalization_gap = 0.08

[estate]
# Parameter contoh; sesuaikan dengan standar agronomi blok kebun aktual
target_sph = 143.0
planting_spacing_meters = 9.0
```

### 3. Aturan Pengabaian Git (`.gitignore`)
```gitignore
# Rust build artifacts
/target/
**/*.rs.bk

# Secrets & local environment
.env
.env.*
!.env.example
*.pem
*.key
secrets/

# Large datasets & raw archives
/data/raw/*.zip
/data/raw/*.tif
/data/raw/*.tiff
/data/interim/
/data/processed/*.parquet

# Generated outputs & model weights
/outputs/
*.safetensors

# IDE & OS temporary files
.vscode/
.idea/
.DS_Store
Thumbs.db
```

---

## 🚀 Panduan CLI

Jalankan `--help` pada *binary* utama untuk melihat seluruh subcommand dan opsi parameter yang tersedia:

```bash
cargo run --release -- --help
```

### 1. Ingesti Dataset (`ingest`)
Mengunduh dataset dari Kaggle API (atau mengemas arsip `.zip` lokal) menjadi berkas Apache Parquet siap latih:

```bash
# Unduh langsung dari Kaggle API
cargo run --release -- ingest --dataset "abdallahalidev/plantvillage-dataset"

# Atau kemas dari berkas ZIP lokal
cargo run --release -- ingest --zip "data/raw/dataset.zip" --resolution 128
```

### 2. Pelatihan Model GPU (`train`)
Melatih arsitektur **ConvNeXt-Nano + Spectral Gate** menggunakan akselerasi GPU melalui WGPU:

```bash
cargo run --release -- train \
  --dataset "data/processed/abdallahalidev_plantvillage-dataset.parquet" \
  --max-samples 30000 \
  --epochs 25 \
  --batch-size 32 \
  --lr 0.0012
```

### 3. Analisis Citra Kebun (`analyze`)
Menganalisis citra peta kebun (`.tif`, `.png`, `.jpg`) secara *streaming* per *tile* dan mengekspor laporan spasial lengkap:

```bash
cargo run --release -- analyze \
  --image "data/raw/kebun.png" \
  --block-id "BLOK-A01" \
  --classifier-weights "outputs/training/convnext_spectral_best.safetensors"
```

*(Gunakan flag `--obfuscate` untuk menyamarkan koordinat geografis asli saat mengekspor GeoJSON untuk distribusi eksternal).*

### 4. Simulasi End-to-End Blok Kebun (`demo`)
Menjalankan simulasi blok kebun seluas **4,00 Ha** dengan pola tanam *Mata Lima*, audit SPH, deteksi titik sisip, dan klasterisasi wabah:

```bash
cargo run --release -- demo
```

---

## 🧪 Contoh Workflow

### Workflow A — Pelatihan Model dari Dataset Parquet
1. Pastikan `KAGGLE_API_TOKEN` aktif di `.env` atau siapkan berkas `.zip` dataset lokal.
2. Jalankan subcommand `ingest` untuk memvalidasi dan mengemas gambar ke format `.parquet`.
3. Jalankan subcommand `train` dengan pembagian data **80% Train / 20% Test**.
4. Buka `outputs/training/training_curves.html` untuk memeriksa kurva konvergensi *loss* dan akurasi sebelum memakai bobot `convnext_spectral_best.safetensors`.

### Workflow B — Analisis Citra Orthomosaic & Verifikasi GIS
1. Pastikan berkas `GeoTIFF` memiliki metadata CRS dan resolusi spasial yang valid.
2. Jalankan subcommand `analyze` dengan menunjuk berkas citra dan bobot `.safetensors` terlatih.
3. Buka `outputs/analysis/plantation_map.html` di browser untuk inspeksi interaktif di atas citra satelit Esri.
4. Muat `outputs/analysis/plantation_census.geojson` ke **QGIS** untuk verifikasi tumpang susun (*overlay*) terhadap peta batas blok kebun.

---

## 📊 Evaluasi Model dan Benchmark

Tabel berikut merangkum catatan pengujian eksperimental pada konfigurasi perangkat keras lokal (Discrete GPU via WGPU). Angka ini merupakan catatan pengembangan awal dan perlu diverifikasi ulang dengan *dataset* citra udara perkebunan aktual sebelum penggunaan operasional:

| Metrik Evaluasi | Nilai Tercatat | Catatan & Syarat Replikasi |
| :--- | :--- | :--- |
| **Total Sampel Tersedia** | `162.916 gambar` | Dikemas ke format Apache Parquet resolusi $128 \times 128$ piksel |
| **Sampel Eksperimen** | `30.000 gambar` | Diambil merata di seluruh kelas pada dataset terproses |
| **Pembagian Data (Split)** | `24.000 Train / 6.000 Test` | Rasio 80% pelatihan dan 20% pengujian independen |
| **Best Test Accuracy** | `90,58%` | Akurasi klasifikasi 4 kelas kondisi kesehatan pada data uji |
| **Best Test Loss** | `0,2634` | Cross-entropy loss terendah dengan *Cosine Annealing LR* |
| **Generalization Gap** | `0,0276` | Selisih *train loss* vs *test loss* pada checkpoint terbaik |
| **Latensi Analisis Spasial** | `~13 ms` | Waktu eksekusi audit 500 pohon, R-Tree, K-Means, & ekspor 4 berkas |

### Protokol Benchmark yang Disarankan
* Pisahkan pengukuran waktu I/O pembacaan file, *decoding* raster, inferensi GPU (setelah *warm-up*), analisis spasial, dan penulisan ekspor.
* Catat spesifikasi lengkap perangkat keras (model GPU, driver Vulkan/DX12, CPU, kapasitas RAM/VRAM) serta versi toolchain Rust pada setiap laporan pengujian.

---

<div align="center">
  <img src="https://capsule-render.vercel.app/api?type=rect&color=0:064e3b,50:10b981,100:064e3b&height=3&width=100%" alt="Section Divider" />
</div>

## 🔐 Keamanan dan Privasi

Keamanan merupakan proses berkelanjutan. Penggunaan Rust, SafeTensors, dan validasi *checksum* membantu mengurangi kelas kerentanan tertentu, namun kontrol operasional berikut wajib tetap diterapkan:

1. **Pengelolaan Rahasia & API Token:** Jangan pernah menuliskan `KAGGLE_API_TOKEN`, kunci privat, atau kredensial ke dalam kode sumber, README, log, atau argumen CLI. Segera lakukan rotasi token jika pernah terunggah ke repositori publik.
2. **Proteksi ZIP Slip & Arsip Berbahaya:** Modul `kaggle-ingestor` wajib menolak *path* absolut, urutan *traversal* (`../`), *symlink* keluar direktori kerja, serta membatasi ukuran total ekstraksi untuk mencegah *archive bomb*.
3. **Validasi Input & Batas Memori:** Batasi ukuran berkas raster, dimensi gambar, dan ukuran *batch* agar tidak memicu kehabisan memori (*OOM*) atau *integer overflow* saat alokasi buffer piksel.
4. **Integritas Dataset & Artefak Model:** Gunakan verifikasi hash **SHA-256** untuk mendeteksi korupsi berkas dan pastikan bobot `.safetensors` hanya dimuat dari sumber terverifikasi dengan struktur tensor yang sesuai.
5. **Privasi Koordinat Perkebunan:** Koordinat blok HGU dan posisi tanaman merupakan data operasional sensitif. Gunakan flag `--obfuscate` bila membagikan keluaran GeoJSON ke pihak eksternal dan batasi akses direktori `data/` serta `outputs/`.
6. **Audit Dependensi Rust:** Jalankan pemeriksaan keamanan *supply-chain* secara berkala:

```bash
cargo install --locked cargo-audit cargo-deny
cargo audit
cargo deny check
```

### Checklist Keamanan Sebelum Rilis
- [ ] Tidak ada token atau kredensial rahasia di dalam kode sumber maupun riwayat Git.
- [ ] Berkas `.env`, arsip `.zip`, `.parquet`, dan bobot besar tercakup di dalam `.gitignore`.
- [ ] Ekstraksi arsip sudah diuji terhadap skenario *path traversal* (`Zip-Slip`).
- [ ] Input citra tanpa CRS ditangani secara eksplisit tanpa mengarang koordinat GPS palsu.
- [ ] Log aplikasi tidak mencetak nilai token, isi `.env`, atau koordinat presisi sensitif.
- [ ] Seluruh pengujian (`cargo test`), linter (`cargo clippy`), dan audit (`cargo audit`) lulus.

---

## 🧪 Pengujian dan Quality Gate

* **Unit Test:** Menguji fungsi deterministik seperti parser konfigurasi, transformasi *affine*, kalkulasi indeks RGB (`ExG`/`VARI`), perhitungan luas & SPH, serta deduplikasi NMS.
* **Integration Test:** Menguji alur lintas-modul menggunakan *fixture* kecil untuk skenario GeoTIFF ber-CRS, citra non-georeferensi, sanitasi arsip ZIP, dan validasi skema keluaran GeoJSON.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
```

---

## 📈 Monitoring, Logging, dan Troubleshooting

| Gejala | Kemungkinan Penyebab | Langkah Pemeriksaan Awal |
| :--- | :--- | :--- |
| **Kompilasi Gagal** | Toolchain Rust belum terpasang atau linker C++ belum tersedia | Periksa `rustc --version` dan instalasi C++ Build Tools |
| **GPU Tidak Terdeteksi** | Driver Vulkan/DX12 usang atau berjalan di lingkungan tanpa GPU | Perbarui driver GPU resmi atau atur `ARBORSIGHT_GPU_PREFERENCE=auto` |
| **Konsumsi RAM Tinggi** | Ukuran *tile* atau *batch size* terlalu besar untuk kapasitas RAM/VRAM | Kecilkan `tile_size` di `arborsight.toml` dan `--batch-size` saat training |
| **Titik Bergeser di Peta** | Citra input tidak memiliki tag GeoTIFF atau CRS tidak sesuai | Pastikan input berupa GeoTIFF ber-CRS atau gunakan mode grid lokal |
| **Deteksi Ganda di Tepi** | Rasio *overlap* tinggi dengan ambang jarak NMS terlalu kecil | Sesuaikan parameter jarak minimum deduplikasi pada `pipeline.rs` |
| **Arsip ZIP Ditolak** | Struktur path arsip tidak aman atau melebihi batas ukuran | Periksa log `sanitizer.rs` dan integritas berkas arsip sumber |

---

## ⚖️ Keterbatasan Sistem

1. **Keterbatasan Sensor RGB:** Indeks visual berbasis RGB membantu deteksi perubahan warna kanopi, namun tidak mengukur kandungan klorofil secara langsung maupun menggantikan sensor multispektral/termal.
2. **Domain Shift Dataset:** Model yang dilatih pada citra daun jarak dekat tidak otomatis akurat pada citra tajuk kelapa sawit dari udara tanpa pelatihan ulang dengan dataset domain perkebunan.
3. **Georeferensi Citra Standar:** Berkas `.png` dan `.jpg` biasa tidak menyimpan informasi koordinat GPS bawaan seperti berkas `GeoTIFF`.
4. **Kanopi Tumpang Tindih (*Overlapping Canopy*):** Pada blok tanaman dewasa dengan pelepah saling menutup rapat, akurasi deteksi pusat tajuk bergantung pada resolusi spasial citra dan kualitas anotasi pelatihan.
5. **Variasi Pola Tanam Lapangan:** Kondisi kontur berbukit, terasering, dan aliran sungai di lapangan dapat menyebabkan posisi tanam aktual menyimpang dari grid geometris *Mata Lima* ideal.

---

## 🗺️ Roadmap

* **Phase 1 — Fondasi Proyek:** Konfigurasi workspace modular, penanganan error terpusat, dan *quality gate* CI.
* **Phase 2 — Data & Geospasial:** Validasi metadata raster, *streaming tiling*, transformasi *affine*, dan ekspor GeoJSON/HTML terverifikasi.
* **Phase 3 — Computer Vision:** Pelatihan detektor tajuk berbasis anotasi *orthomosaic* sawit dan evaluasi metrik per kelas.
* **Phase 4 — Spatial Analytics:** Penyempurnaan evaluasi pola tanam *Mata Lima* pada kontur tidak beraturan dan analisis klaster spasial.
* **Phase 5 — Keamanan & Rilis:** Audit dependensi berkala, penyusunan `SECURITY.md`, dan dokumentasi *model card* lengkap.

---

## 🤝 Kontribusi

Kontribusi pengembangan terbuka melalui *issue* maupun *pull request*:

1. Buat *branch* baru dari `main` untuk setiap fitur atau perbaikan (*bugfix*).
2. Pastikan perubahan disertai *unit test* atau *integration test* yang relevan.
3. Jalankan `cargo fmt`, `cargo clippy`, dan `cargo test` sebelum mengajukan *pull request*.
4. Jangan menyertakan token API, kredensial lokal, atau data koordinat kebun rahasia di dalam *commit* maupun lampiran *issue*.

---

## 📜 Lisensi dan Atribusi Data

Proyek ini menggunakan lisensi **MIT** untuk kode sumber (pastikan berkas `LICENSE` tersedia di direktori utama repositori). Ketentuan lisensi kode sumber berlaku terpisah dari lisensi masing-masing dataset publik, citra drone, maupun layanan *tile* peta satelit pihak ketiga yang digunakan saat visualisasi.

---

## 📚 Referensi Teknis

* [The Rust Programming Language & Cargo Book](https://doc.rust-lang.org/cargo/)
* [Burn Deep Learning Framework Documentation](https://burn.dev/)
* [WGPU Cross-Platform Graphics & Compute API](https://wgpu.rs/)
* [Hugging Face SafeTensors Specification](https://github.com/huggingface/safetensors)
* [Apache Arrow & Apache Parquet Columnar Format](https://arrow.apache.org/)
* [OGC GeoTIFF Standard & RFC 7946 GeoJSON Specification](https://datatracker.ietf.org/doc/html/rfc7946)
* [RustSec Advisory Database & `cargo-audit`](https://rustsec.org/)

---

<div align="center">

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:064e3b,50:10b981,100:064e3b&height=3&width=100%" alt="Section Divider" />

## 👨‍💻 Pengembang

<br/>

<a href="https://github.com/kyyyyyykyyy">
  <img src="https://readme-typing-svg.demolab.com?font=JetBrains+Mono&weight=700&size=22&duration=3500&pause=1200&color=10B981&center=true&vCenter=true&width=600&height=40&lines=Muhamad+Adzky+Maulana;Systems+%26+Spatial+GeoAI+Engineer" alt="Developer Name Animation" />
</a>

<p>
  <strong>Systems Engineering · Spatial GeoAI · Computer Vision · Rust Development</strong>
</p>

<p>
  <a href="https://github.com/kyyyyyykyyy">
    <img src="https://img.shields.io/badge/GitHub-@kyyyyyykyyy-181717?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Profile" />
  </a>
</p>

<br/>

> **Catatan Penggunaan:** *ArborSight-GeoAI dikembangkan sebagai alat bantu analisis spasial. Hasil klasifikasi citra bukan merupakan diagnosis agronomi final, klaster spasial bukan bukti epidemiologis kausalitas penyakit, dan hasil simulasi bukan pengganti survei lapangan aktual.*

<!-- Animated Footer Banner -->
<img src="https://capsule-render.vercel.app/api?type=waving&color=0:10b981,50:059669,100:064e3b&height=130&section=footer&animation=twinkling" width="100%" alt="ArborSight-GeoAI Animated Footer" />

<sub>Built with Rust, geospatial intelligence, careful validation, and responsible AI principles.</sub>

</div>
