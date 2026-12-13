<div align="center">
<!-- Decorative animated header. This is an externally hosted SVG image, not executable code. -->
<img src="https://capsule-render.vercel.app/api?type=waving&color=0:0b1220,45:064e3b,100:10b981&height=240&section=header&text=ArborSight-GeoAI&fontSize=56&fontColor=ffffff&fontAlignY=37&desc=Spatial%20Remote%20Sensing%20%7C%20Computer%20Vision%20%7C%20Plantation%20Analytics&descSize=16&descAlignY=59&animation=fadeIn" width="100%" alt="ArborSight-GeoAI animated header" />
<!-- Animated typing tagline. If the external service is unavailable, the project title and description below remain readable. -->
<a href="https://github.com/kyyyyyykyyy/arborsight">
  <img src="https://readme-typing-svg.demolab.com?font=JetBrains+Mono&weight=600&size=17&duration=3200&pause=900&color=10B981&center=true&vCenter=true&multiline=false&width=850&height=48&lines=Geospatial+Intelligence+for+Plantation+Monitoring;Rust-powered+Data+Processing+and+Computer+Vision;From+Raster+Tiles+to+Actionable+Field+Reports" alt="Animated ArborSight project tagline" />
</a>
<p>
  <img src="https://img.shields.io/badge/Language-Rust-DEA584?style=for-the-badge&logo=rust&logoColor=white" alt="Rust language" />
  <img src="https://img.shields.io/badge/Domain-GeoAI-0F766E?style=for-the-badge" alt="GeoAI" />
  <img src="https://img.shields.io/badge/Computer_Vision-Research_Prototype-2563EB?style=for-the-badge" alt="Computer vision research prototype" />
  <img src="https://img.shields.io/badge/Status-Under_Development-F59E0B?style=for-the-badge" alt="Under development" />
</p>
<p>
  <img src="https://img.shields.io/badge/GPU_Backend-WGPU%20%2F%20Burn-7C3AED?style=flat-square" alt="WGPU and Burn" />
  <img src="https://img.shields.io/badge/Geospatial-GeoTIFF%20%7C%20GeoJSON-059669?style=flat-square" alt="Geospatial formats" />
  <img src="https://img.shields.io/badge/Data-Arrow%20%2F%20Parquet-0284C7?style=flat-square" alt="Arrow and Parquet" />
  <img src="https://img.shields.io/badge/Security-Validation%20First-0F766E?style=flat-square" alt="Security validation first" />
</p>
<p><strong>Rust-based spatial remote-sensing and computer-vision project for plantation monitoring.</strong></p><p>
  <a href="#-ringkasan-proyek">Overview</a> ·
  <a href="#-arsitektur-sistem">Architecture</a> ·
  <a href="#-instalasi">Installation</a> ·
  <a href="#-keamanan-dan-privasi">Security</a> ·
  <a href="#-pengembang">Developer</a>
</p></div>Status dokumentasi: README ini merupakan dokumentasi pengembangan berdasarkan rancangan dan informasi proyek yang tersedia. Nama modul, nama berkas keluaran, subcommand, dan angka eksperimen di bawah harus dicocokkan dengan implementasi repositori sebelum dipakai sebagai bukti bahwa seluruh fitur telah berjalan. README tidak menggantikan pengujian perangkat lunak, audit keamanan, validasi agronomi, ataupun validasi lapangan.

📚 Daftar Isi
- Ringkasan Proyek
- Tujuan dan Ruang Lingkup
- Prinsip Desain
- Fitur Utama
- Arsitektur Sistem
- Alur Pemrosesan End-to-End
- Modul dan Struktur Workspace
- Landasan Geospasial dan Agronomi
- Pipeline Computer Vision dan Deep Learning
- Manajemen Dataset
- Format Input dan Output
- Tech Stack
- Persyaratan Sistem
- Instalasi
- Konfigurasi
- Panduan CLI
- Contoh Workflow
- Evaluasi Model dan Benchmark
- Keamanan dan Privasi
- Pengujian dan Quality Gate
- Monitoring, Logging, dan Troubleshooting
- Keterbatasan Sistem
- Roadmap
- Kontribusi
- Lisensi dan Atribusi Data
- Referensi Teknis
- Pengembang
🌱 Ringkasan Proyek
ArborSight-GeoAI adalah rancangan sistem Geospatial Artificial Intelligence (GeoAI) untuk membantu proses pemantauan perkebunan melalui kombinasi pengolahan citra, analisis spasial, dan pembelajaran mesin. Sistem diarahkan untuk mengolah citra udara atau citra penginderaan jauh, mengidentifikasi kandidat tajuk tanaman, mengelompokkan kondisi visual tanaman, melakukan analisis spasial terhadap hasil deteksi, serta menyajikan keluaran yang dapat diperiksa kembali oleh analis atau tim lapangan.

Proyek ini menggunakan Rust sebagai bahasa utama pada rancangan pipeline. Ekosistem yang direncanakan mencakup Burn untuk model pembelajaran mesin, WGPU untuk backend komputasi GPU lintas platform, Apache Arrow/Parquet untuk penyimpanan data terstruktur, serta format geospasial seperti GeoTIFF dan GeoJSON untuk pertukaran data dengan perangkat lunak GIS.

ArborSight tidak dimaksudkan untuk menggantikan pemeriksaan agronomis di lapangan. Hasil model merupakan indikasi berbasis data citra, bukan diagnosis penyakit yang berdiri sendiri. Temuan seperti stres tajuk, pokok mati, titik kosong, atau klaster anomali tetap perlu ditinjau melalui inspeksi lapangan dan sumber data yang sesuai.
Identitas Singkat
Atribut	Keterangan
Nama proyek	ArborSight-GeoAI
Domain	GeoAI, remote sensing, computer vision, plantation analytics
Bahasa utama	Rust
Pendekatan	Modular pipeline dan pemrosesan tile
Area penggunaan	Audit spasial dan pemantauan perkebunan
Status	Research / development prototype
Pengembang	Muhamad Adzky Maulana
Repositori yang dicantumkan pada draft	kyyyyyykyyy/arborsight


Apa yang Ingin Diselesaikan?
Pekerjaan pemantauan perkebunan dapat melibatkan banyak citra, koordinat, catatan inspeksi, dan rekap blok. Jika seluruh proses dikerjakan secara manual, analis perlu mengulang pekerjaan seperti memeriksa citra, menandai objek, menghitung populasi, mencatat lokasi anomali, dan menyiapkan laporan.

ArborSight dirancang untuk merapikan alur tersebut menjadi pipeline yang dapat diulang. Tujuannya bukan sekadar menghasilkan peta yang terlihat menarik, tetapi menyediakan hubungan yang dapat ditelusuri antara:
1. Data masukan — dari mana citra dan label diperoleh.
2. Pemrosesan — bagaimana citra dipotong, dinormalisasi, dan dianalisis.
3. Hasil model — prediksi kelas, confidence, dan informasi pendukung.
4. Analisis spasial — bagaimana hasil dikaitkan dengan posisi geografis.
5. Keluaran — berkas peta, tabel, dan ringkasan yang dapat diverifikasi.
🎯 Tujuan dan Ruang Lingkup
Tujuan
- Menyediakan pipeline pemrosesan citra perkebunan yang modular.
- Membantu mengidentifikasi kandidat posisi tanaman dan kondisi visual tajuk.
- Membantu menghitung populasi tanaman pada area yang memiliki batas dan georeferensi yang memadai.
- Menyajikan kandidat titik kosong berdasarkan pola tanam dan toleransi jarak yang dapat dikonfigurasi.
- Menyajikan distribusi spasial anomali agar inspeksi lapangan dapat diprioritaskan.
- Menghasilkan keluaran terstruktur yang bisa diperiksa di aplikasi GIS.
- Menyediakan praktik keamanan untuk data citra, koordinat, dataset, model, dan kredensial.
Di Dalam Ruang Lingkup
- Pembacaan citra raster yang didukung oleh implementasi.
- Pemotongan citra besar menjadi tile dengan ukuran dan overlap terkonfigurasi.
- Deteksi atau estimasi kandidat tajuk tanaman.
- Klasifikasi kondisi visual berdasarkan model yang telah dilatih.
- Perhitungan indeks visual berbasis kanal RGB apabila input memenuhi prasyaratnya.
- Pengindeksan objek spasial untuk mempercepat pencarian tetangga.
- Analisis pola tanam dan kandidat titik kosong berdasarkan parameter lapangan.
- Klasterisasi lokasi anomali.
- Ekspor hasil ke format yang dapat dibaca sistem lain.
Di Luar Ruang Lingkup
- Menjamin diagnosis Ganoderma boninense hanya dari foto RGB.
- Menggantikan pengujian laboratorium atau pemeriksaan ahli tanaman.
- Menjamin angka produksi TBS atau hasil panen.
- Menetapkan rekomendasi pestisida, dosis, atau tindakan kimia secara otomatis.
- Menjamin jumlah pohon hanya dari citra tanpa validasi batas blok, resolusi, dan kondisi kanopi.
- Menjamin akurasi yang sama pada semua kebun, musim, kamera, sensor, dan kondisi pencahayaan.
- Mengklaim keamanan absolut atau bebas dari seluruh kerentanan.
🧭 Prinsip Desain
1. Reproducibility
Setiap eksperimen perlu menyimpan konfigurasi, versi kode, versi dataset, pembagian data, parameter pelatihan, dan informasi perangkat keras. Hasil pengujian yang tidak memiliki catatan tersebut tidak cukup untuk dibandingkan secara ilmiah.
2. Modularitas
Pemrosesan data, geometri raster, inferensi model, analisis spasial, dan ekspor dipisahkan ke modul yang memiliki batas tanggung jawab jelas. Perubahan pada satu modul sebaiknya tidak memaksa perubahan yang tidak berkaitan pada modul lainnya.
3. Fail Safely
Jika citra tidak mempunyai georeferensi, sistem tidak boleh mengarang koordinat GPS. Jika CRS tidak diketahui, operasi yang membutuhkan koordinat dunia harus dihentikan atau menggunakan mode grid lokal yang diberi label dengan jelas.

Jika bobot model tidak cocok, file rusak, atau konfigurasi tidak valid, proses harus menghasilkan pesan kesalahan yang dapat dipahami, bukan melanjutkan dengan keluaran yang tampak valid tetapi salah.
4. Explicit Configuration
Nilai seperti jarak tanam, orientasi barisan, luas blok, ambang confidence, ukuran tile, overlap, dan batas memori harus berasal dari konfigurasi yang tercatat. Nilai contoh dalam README tidak boleh dianggap sebagai rekomendasi agronomi universal.
5. Human Review
Hasil otomatis ditampilkan sebagai kandidat atau indikasi. Keputusan yang berdampak pada tindakan agronomi tetap memerlukan peninjauan petugas yang berwenang.
6. Security by Design
Kredensial tidak disimpan di source code, arsip tidak diekstrak secara sembarangan, input tidak dipercaya begitu saja, file besar dibatasi, dan ekspor koordinat sensitif dikendalikan.
✨ Fitur Utama
Fitur di bawah menjelaskan sasaran arsitektur. Status implementasi aktual perlu diverifikasi melalui source code, pengujian, dan hasil eksekusi pada repositori.

Area	Kapabilitas yang dirancang	Catatan validasi
Dataset ingestion	Mengambil atau membaca dataset lokal	Perlu validasi lisensi, checksum, dan struktur arsip
Image tiling	Memecah raster besar menjadi tile	Perlu uji batas tile dan overlap
Vision	Deteksi kandidat tajuk dan klasifikasi kondisi visual	Perlu anotasi dan evaluasi terpisah
Spectral features	Menghitung indeks RGB seperti ExG atau VARI	Bukan pengukuran klorofil langsung
Spatial index	Pencarian tetangga dengan R-Tree	R-Tree adalah indeks, bukan pembentuk pola tanam
Planting grid	Menguji kandidat posisi terhadap grid tanam	Perlu batas blok, arah baris, dan jarak lokal
Hotspot analysis	Pengelompokan titik anomali	Klaster bukan bukti penyebaran penyakit
GIS export	GeoJSON, CSV, JSON, dan peta HTML	CRS, metadata, dan privasi harus diperiksa
GPU compute	Backend Burn/WGPU jika tersedia	Fallback dan kompatibilitas perangkat harus diuji


Kategori Kondisi Visual
Draft rancangan menyebut empat kategori berikut. Definisi label final harus ditetapkan di pedoman anotasi agar tidak terjadi perbedaan interpretasi antar-anotator.
Label	Makna operasional yang disarankan	Batas interpretasi
Healthy	Tajuk tampak relatif normal pada citra	Tidak membuktikan tanaman bebas penyakit
Early Stress	Ada perubahan visual yang patut ditinjau	Penyebabnya bisa beragam dan tidak spesifik
Pest or Fungus	Ada gejala visual yang konsisten dengan gangguan tanaman	Tidak boleh diperlakukan sebagai diagnosis patogen
Dead Standing	Kandidat pokok mati atau tajuk sangat rusak	Perlu konfirmasi lapangan


🏗️ Arsitektur Sistem
Arsitektur tingkat tinggi dibagi menjadi empat tahap. Diagram ini menggambarkan aliran konseptual, bukan bukti bahwa setiap modul telah selesai diimplementasikan.
```mermaid
flowchart TD
    A[Dataset atau Citra Kebun] --> B[Validasi Input dan Metadata]
    B --> C[Ingesti dan Sanitasi]
    C --> D[Tile Raster dan Transformasi Koordinat]
    D --> E[Ekstraksi Fitur Citra]
    E --> F[Deteksi Kandidat Tajuk]
    F --> G[Klasifikasi Kondisi Visual]
    G --> H[Analisis Spasial]
    H --> I[Validasi dan Quality Check]
    I --> J[GeoJSON / CSV / JSON / HTML]
    J --> K[Peninjauan Analis dan Tim Lapangan]
```
Lapisan 1 — Ingesti dan Manajemen Data
Lapisan ini bertanggung jawab menerima input, memeriksa format, memvalidasi metadata, dan menyiapkan data untuk tahap berikutnya.

Tanggung jawab utama:
- Memeriksa ekstensi dan format berdasarkan isi file, bukan hanya nama file.
- Membatasi ukuran file dan jumlah entri arsip.
- Memastikan proses ekstraksi arsip tidak dapat menulis di luar direktori kerja.
- Merekam sumber dataset, tanggal pengambilan, lisensi, dan checksum.
- Menolak data yang rusak atau tidak memenuhi skema.
- Menghasilkan manifest agar asal-usul data dapat ditelusuri.
Lapisan 2 — Pelatihan dan Manajemen Model
Lapisan ini menyiapkan data, melatih model, mengevaluasi performa, dan menyimpan artefak model. Model tidak boleh dipromosikan ke penggunaan analisis sebelum melewati evaluasi yang ditentukan.

Tanggung jawab utama:
- Memisahkan data latih, validasi, dan uji.
- Menghindari kebocoran data antar-tile dari lokasi atau pohon yang sama.
- Menyimpan parameter dan versi eksperimen.
- Menghasilkan metrik per kelas dan confusion matrix.
- Menyimpan model dengan format yang sesuai dan memverifikasi integritas artefaknya.
Lapisan 3 — Inferensi dan Analisis Spasial
Lapisan ini membaca citra yang akan dianalisis, menghasilkan tile, menjalankan inferensi, mengubah posisi hasil ke sistem koordinat yang benar, dan melakukan analisis spasial.

Tanggung jawab utama:
- Memastikan CRS diketahui sebelum mengekspor koordinat geografis.
- Mengelola overlap antar-tile agar objek di tepi tile tidak dihitung berulang.
- Menyimpan confidence dan informasi asal tile.
- Menggabungkan prediksi duplikat melalui aturan yang terdokumentasi.
- Memisahkan prediksi model dari hasil analisis geometris.
Lapisan 4 — Ekspor dan Visualisasi
Lapisan ini menghasilkan keluaran yang mudah dibaca, dapat diaudit, dan tidak membocorkan informasi sensitif secara tidak sengaja.

Tanggung jawab utama:
- Menyertakan CRS, waktu pemrosesan, versi model, dan ID blok.
- Memastikan koordinat berada dalam rentang yang masuk akal.
- Menyediakan opsi penyamaran koordinat jika diperlukan.
- Menghasilkan laporan kegagalan atau data yang tidak dapat diproses.
- Menjaga agar dashboard HTML tidak menyisipkan data rahasia.
🔄 Alur Pemrosesan End-to-End
Tahap 1 — Menyiapkan Data
Pengguna memilih dataset pelatihan atau citra kebun untuk dianalisis. Sistem memeriksa format, ukuran, metadata, sumber, serta hak penggunaan data. Pada tahap ini, file yang tidak valid harus dihentikan sebelum masuk ke pemrosesan yang lebih berat.
Tahap 2 — Validasi Georeferensi
Untuk GeoTIFF, sistem membaca informasi transformasi raster dan CRS. Koordinat piksel dipetakan ke koordinat pada CRS raster. Reproyeksi ke WGS84 dilakukan melalui transformasi CRS yang benar, bukan dengan menganggap koordinat raster selalu berupa latitude dan longitude.

Untuk PNG atau JPG biasa, sistem tidak memiliki dasar untuk mengklaim koordinat GPS. File semacam ini hanya boleh diproses dalam mode citra lokal kecuali pengguna menyediakan georeferensi tambahan.
Tahap 3 — Membuat Tile
Citra besar dibagi menjadi bagian-bagian berukuran terkontrol. Overlap dapat digunakan untuk mengurangi risiko objek terpotong di batas tile. Setiap tile menyimpan informasi indeks tile dan transformasi yang diperlukan untuk mengembalikan lokasi prediksi ke citra asal.
Tahap 4 — Deteksi Kandidat Tajuk
Model deteksi mencari kandidat lokasi dan ukuran tajuk berdasarkan citra masukan. Hasilnya perlu memiliki confidence score, identitas tile, dan koordinat piksel. Deteksi yang berada pada area overlap perlu digabungkan dengan mekanisme deduplikasi.
Tahap 5 — Klasifikasi Kondisi Visual
Patch citra atau fitur visual yang relevan diteruskan ke model klasifikasi. Jika model menggabungkan fitur visual dan indeks RGB, kedua sumber informasi harus diselaraskan pada skala dan lokasi yang sama.
Tahap 6 — Analisis Spasial
Hasil deteksi diproyeksikan ke koordinat yang sesuai, kemudian digunakan untuk penghitungan populasi, pencarian kandidat titik kosong, atau klasterisasi anomali. Semua parameter jarak harus menggunakan satuan yang tepat. Perhitungan jarak dalam derajat latitude/longitude tidak boleh diperlakukan sebagai jarak meter biasa.
Tahap 7 — Quality Check
Sistem memeriksa jumlah objek, rentang koordinat, duplikasi, data tanpa georeferensi, kelas yang tidak dikenal, dan nilai confidence. Anomali pada hasil harus dicatat.
Tahap 8 — Ekspor dan Tinjauan
Hasil diekspor dan dibuka melalui perangkat GIS atau dashboard. Pengguna memeriksa kandidat yang penting sebelum menggunakannya sebagai dasar tindakan lapangan.
📦 Modul dan Struktur Workspace
Draft proyek menggunakan pendekatan Cargo workspace dengan beberapa crate. Struktur berikut adalah rancangan direktori yang perlu disesuaikan dengan file aktual di repositori.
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
Tanggung Jawab Modul
Modul	Tanggung jawab	Batas tanggung jawab
arborsight-core	Tipe inti, konfigurasi, error, dan entitas perkebunan	Tidak menjalankan inferensi
kaggle-ingestor	Mengambil atau membaca dataset dan memvalidasi arsip	Tidak memutuskan kualitas agronomi label
geo-tiler	Membaca raster, membagi tile, dan transformasi geometri	Tidak mengklasifikasikan tanaman
spectral-math	Perhitungan indeks berbasis kanal citra	Tidak menyimpulkan diagnosis penyakit
vision-engine	Deteksi, klasifikasi, pelatihan, dan pemuatan model	Tidak menetapkan rekomendasi tindakan lapangan
spatial-analytics	Grid tanam, pencarian spasial, dan klasterisasi	Tidak mengubah koordinat tanpa CRS yang jelas
geo-exporter	Ekspor laporan dan peta	Tidak menghapus metadata penting tanpa aturan
arborsight-cli	Antarmuka pengguna berbasis terminal	Tidak menyimpan kredensial di argumen command line


Prinsip Dependensi Antar-Modul
- Modul inti menjadi sumber tipe data bersama.
- Modul pemrosesan tidak boleh mengubah data mentah secara diam-diam.
- Modul model mengembalikan hasil beserta confidence dan metadata inferensi.
- Modul spasial menerima koordinat yang telah memiliki sistem referensi yang jelas.
- Modul ekspor hanya menerima objek hasil yang sudah melewati validasi.
- Error diteruskan dengan konteks yang cukup tanpa membocorkan token atau path rahasia.
🌴 Landasan Geospasial dan Agronomi
1. Stand Per Hectare (SPH)
SPH menggambarkan jumlah pokok per satuan luas. Perhitungan dasar yang dapat digunakan adalah:
\[
SPH = \frac{N}{A}
\]
Keterangan:
- SPH adalah jumlah pokok per hektare.
- N adalah jumlah pokok yang terhitung pada area analisis.
- A adalah luas area dalam hektare.
Nilai populasi optimal tidak boleh ditetapkan sebagai konstanta universal. Draft awal menyebut kisaran 136–143 pokok/Ha serta jarak tanam 9,0–9,2 meter untuk pola Mata Lima. Kisaran tersebut dipertahankan sebagai informasi awal dari draft, tetapi pengguna wajib memverifikasinya terhadap rekomendasi agronomi, varietas, kondisi lahan, umur tanaman, dan standar perusahaan atau lokasi penelitian.

Sistem sebaiknya membaca nilai target dari konfigurasi, bukan menanamkannya langsung ke source code.
2. Pola Tanam Mata Lima
Pola Mata Lima merupakan susunan tanam segitiga. Untuk membangun grid acuan, sistem memerlukan sekurang-kurangnya:
- batas area blok;
- titik atau garis referensi barisan;
- jarak tanam aktual;
- orientasi barisan;
- titik awal grid;
- toleransi posisi;
- sistem koordinat proyeksi dengan satuan jarak yang benar.
R-Tree tidak membentuk pola tanam dengan sendirinya. R-Tree adalah struktur indeks untuk mempercepat pencarian objek spasial. Pembentukan grid dan pemeriksaan lokasi kosong harus dikerjakan oleh algoritma geometri terpisah. R-Tree kemudian dapat membantu menemukan tanaman terdeteksi yang berada di sekitar posisi grid.
3. Kandidat Titik Kosong
Titik kosong adalah posisi grid yang diperkirakan seharusnya memiliki tanaman tetapi tidak memiliki deteksi yang cocok dalam radius toleransi. Algoritma perlu membedakan beberapa keadaan:
- posisi grid benar-benar tidak memiliki kandidat tanaman;
- tanaman ada tetapi tidak terdeteksi karena tertutup kanopi;
- georeferensi bergeser;
- batas blok tidak akurat;
- tanaman berada di luar pola standar;
- data citra terlalu buram atau terhalang.
Karena itu, keluaran yang aman adalah kandidat titik kosong, bukan klaim pasti bahwa tanaman hilang.
4. Koordinat GeoTIFF dan Transformasi Affine
Transformasi affine raster umumnya menghubungkan kolom dan baris piksel dengan koordinat pada CRS raster. Bentuk umumnya:
\[
X = GT_0 + col \cdot GT_1 + row \cdot GT_2
\]
\[
Y = GT_3 + col \cdot GT_4 + row \cdot GT_5
\]
Nilai X dan Y belum tentu longitude dan latitude. Artinya bergantung pada CRS yang tertulis pada dataset. Jika CRS raster berupa sistem proyeksi, reproyeksi ke WGS84 harus dilakukan menggunakan transformasi koordinat yang sesuai.

Jangan mengubah koordinat menjadi latitude/longitude hanya dengan mengganti nama field. Pastikan metadata CRS tersedia dan transformasi berjalan benar.
5. Indeks Vegetasi Berbasis RGB
Draft menyebut beberapa indeks visual berikut.

Excess Green (ExG) dapat dirumuskan secara sederhana sebagai:
\[
ExG = 2G - R - B
\]
Visible Atmospherically Resistant Index (VARI) sering ditulis sebagai:
\[
VARI = \frac{G-R}{G+R-B}
\]
Implementasi harus menangani penyebut nol atau nilai yang sangat kecil, memastikan skala kanal konsisten, serta mencatat apakah kanal citra berada pada rentang 0–1 atau 0–255.

Indeks RGB dipengaruhi oleh pencahayaan, white balance, sensor, bayangan, dan kondisi atmosfer. Indeks tersebut berguna sebagai fitur visual, tetapi bukan pengukuran klorofil langsung dan tidak cukup untuk menyimpulkan jenis patogen.
6. Klasterisasi Hotspot
Klasterisasi dapat digunakan untuk merangkum kedekatan geografis titik anomali. K-Means membutuhkan jumlah klaster k yang ditentukan atau dipilih melalui prosedur evaluasi. Untuk data spasial, jarak harus dihitung pada CRS proyeksi yang sesuai atau menggunakan metrik geodesik yang tepat.

Klaster yang terbentuk hanya menunjukkan pola kedekatan data. Klaster tidak membuktikan arah, kecepatan, atau mekanisme penyebaran penyakit. Untuk memodelkan penyebaran, dibutuhkan data waktu, survei lapangan, dan metode epidemiologi yang sesuai.
🧠 Pipeline Computer Vision dan Deep Learning
1. Akuisisi dan Pemeriksaan Citra
Sebelum citra masuk ke model, pipeline perlu memeriksa:
- ukuran dan jumlah kanal;
- tipe data piksel;
- rentang nilai kanal;
- orientasi dan metadata;
- keberadaan georeferensi;
- blur, overexposure, underexposure, dan bayangan;
- perbedaan resolusi spasial antar-sumber.
Jika citra memiliki beberapa sumber sensor, perbedaan karakteristik sensor perlu ditangani melalui normalisasi atau kalibrasi yang tercatat.
2. Image Tiling
Citra besar diproses dalam tile untuk mengendalikan pemakaian memori. Ukuran tile 128 × 128 disebut pada draft awal sebagai ukuran dataset yang direncanakan. Ukuran ini bukan aturan universal dan harus diuji terhadap ukuran objek, resolusi citra, dan kebutuhan receptive field model.

Parameter tiling yang perlu dicatat:
Parameter	Arti
tile_width	Lebar tile dalam piksel
tile_height	Tinggi tile dalam piksel
overlap	Area tumpang tindih antar-tile
padding_mode	Perlakuan pada tepi citra
nodata_policy	Penanganan piksel tanpa data
batch_size	Jumlah tile yang diproses dalam satu batch


3. Deteksi Tajuk
Draft menyebut pendekatan CenterNet untuk memprediksi titik pusat dan ukuran kandidat tajuk. Untuk penggunaan nyata, model perlu dilatih atau disesuaikan dengan dataset citra perkebunan yang memiliki anotasi titik pusat atau bounding box yang konsisten.

Tantangan yang perlu diuji meliputi:
- tajuk yang saling tumpang tindih;
- variasi umur tanaman;
- bayangan;
- tanaman yang sebagian tertutup;
- resolusi citra yang berubah;
- objek dekat batas tile;
- perubahan orientasi dan ketinggian kamera.
Non-Maximum Suppression (NMS) atau metode penggabungan kandidat lain perlu disetel berdasarkan karakteristik detektor. Threshold yang terlalu tinggi dapat menghapus objek berdekatan, sedangkan threshold yang terlalu rendah dapat menghasilkan deteksi ganda.
4. Klasifikasi dengan ConvNeXt-Nano
Draft awal merencanakan backbone ConvNeXt-Nano yang dipadukan dengan fitur spektral melalui mekanisme feature fusion. Rincian layer, dimensi tensor, ukuran patch, dan mekanisme gate harus mengikuti implementasi model sebenarnya.

Fitur RGB dan fitur spektral harus diselaraskan. Jika model menerima fitur tambahan, README atau model card perlu menjelaskan:
- fitur apa yang digunakan;
- rumus perhitungan fitur;
- normalisasi yang diterapkan;
- cara menangani nilai tidak valid;
- bentuk tensor masukan;
- metode fusi fitur;
- konfigurasi backbone dan head;
- versi bobot model.
5. Pembagian Data
Draft awal menyebut pembagian 80% pelatihan dan 20% pengujian. Untuk eksperimen yang lebih kuat, disarankan menyediakan validation split tersendiri dan menjaga pemisahan berdasarkan lokasi, blok, tanggal penerbangan, atau identitas pohon.

Jangan membagi tile secara acak apabila tile dari citra atau pohon yang sama dapat masuk ke train dan test. Hal itu dapat menyebabkan data leakage dan menghasilkan estimasi performa yang terlalu optimistis.
6. Strategi Pelatihan
Draft menyebut penggunaan Cosine Annealing Learning Rate. Konfigurasi lengkap yang perlu dicatat:
- optimizer;
- learning rate awal dan minimum;
- weight decay;
- jumlah epoch;
- batch size;
- seed;
- augmentasi;
- class weighting atau sampler;
- early stopping;
- checkpoint selection rule;
- perangkat keras dan backend.
7. Penyimpanan Model
Draft merencanakan penyimpanan bobot dalam format SafeTensors. Format penyimpanan yang lebih aman tidak berarti file otomatis tepercaya. Artefak model tetap perlu diverifikasi sumber, checksum, ukuran, kompatibilitas arsitektur, dan hak penggunaannya.

Simpan metadata model bersama bobot, misalnya:
{
  "model_name": "convnext_spectral_candidate",
  "model_version": "0.1.0",
  "architecture": "ConvNeXt-Nano plus spectral feature fusion",
  "input_channels": 3,
  "class_names": [
    "Healthy",
    "Early Stress",
    "Pest or Fungus",
    "Dead Standing"
  ],
  "dataset_version": "record-the-real-dataset-version",
  "training_config": "record-the-config-file",
  "evaluation_report": "record-the-report-path"
}
Contoh metadata di atas bersifat ilustratif. Isinya harus disesuaikan dengan arsitektur dan dataset yang benar-benar digunakan.
🗂️ Manajemen Dataset
Dataset yang Disebut pada Draft
Draft awal mencantumkan dataset abdallahalidev/plantvillage-dataset dan menyebut 162.916 gambar valid sebagai basis data, lalu mengambil 30.000 sampel untuk eksperimen. Angka dan sumber tersebut perlu diperiksa kembali terhadap versi dataset, filter file, serta manifest unduhan yang benar.

Catatan domain penting: dataset PlantVillage dikenal sebagai dataset citra daun tanaman dan tidak otomatis merepresentasikan citra udara atau tajuk kelapa sawit. Dataset tersebut tidak boleh dijadikan bukti bahwa model sudah tervalidasi untuk deteksi tajuk, pemetaan populasi sawit, atau diagnosis penyakit sawit dari orthomosaic. Untuk klaim tersebut, diperlukan dataset yang sesuai dengan domain target.
Manifest Dataset
Setiap dataset sebaiknya memiliki manifest yang memuat:
Field	Isi
dataset_id	ID unik dataset
source	URL atau asal data
downloaded_at	Waktu pengambilan
license	Lisensi atau syarat penggunaan
version	Versi dataset
file_count	Jumlah file setelah validasi
sha256	Checksum file atau manifest
label_schema	Skema label
split_strategy	Strategi pembagian train/validation/test
notes	Filter, transformasi, dan pengecualian


Aturan Dataset yang Aman
1. Unduh dataset hanya dari sumber yang jelas.
2. Baca lisensi dataset sebelum mendistribusikan ulang.
3. Jangan menganggap checksum sebagai bukti bahwa sumber data tepercaya; checksum hanya membantu memeriksa perubahan atau kerusakan dibanding nilai acuan.
4. Jangan menjalankan file atau skrip yang ditemukan di dalam arsip dataset.
5. Batasi ukuran arsip, jumlah file, rasio kompresi, ukuran hasil ekstraksi, dan kedalaman direktori.
6. Tolak path absolut, path traversal, dan symlink yang keluar dari direktori ekstraksi.
7. Pisahkan data mentah, data sementara, dan data hasil pemrosesan.
8. Jangan menyimpan data pribadi atau koordinat sensitif dalam dataset publik.
9. Catat transformasi data agar eksperimen dapat diulang.
10. Pastikan label telah ditinjau dan konsisten.
Pedoman Anotasi
Pedoman anotasi perlu menjelaskan definisi setiap kelas, contoh positif, contoh negatif, kasus ambigu, serta aturan untuk citra yang tidak dapat dinilai. Jika dua anotator berbeda pendapat, simpan status uncertain atau minta adjudikasi; jangan memaksakan label tanpa dasar.

Anotasi deteksi tajuk dan anotasi klasifikasi kondisi visual adalah dua jenis tugas berbeda. Keduanya sebaiknya disimpan pada skema yang jelas agar label deteksi tidak tertukar dengan label kondisi tanaman.
🗺️ Format Input dan Output
Input yang Direncanakan
Format	Pemakaian	Catatan
GeoTIFF (.tif, .tiff)	Citra georeferensi	Perlu memeriksa CRS, transformasi, nodata, dan kanal
PNG (.png)	Uji citra atau tile	Tidak membawa GPS secara otomatis
JPEG (.jpg, .jpeg)	Uji citra atau tile	Kompresi lossy dapat mengubah detail
ZIP (.zip)	Paket dataset lokal	Ekstraksi wajib memakai proteksi path dan batas sumber daya
Parquet (.parquet)	Dataset terstruktur	Skema kolom dan metadata harus divalidasi


Dukungan format aktual bergantung pada crate dan decoder yang benar-benar terpasang.
Output yang Direncanakan
Nama keluaran	Tujuan	Isi utama
plantation_map.html	Visualisasi interaktif	Layer hasil analisis dan popup atribut
plantation_census.geojson	Integrasi GIS	Geometri dan atribut kandidat tanaman
field_tasks_mandor.csv	Daftar pemeriksaan lapangan	ID objek, koordinat, kelas, dan catatan
block_summary.json	Ringkasan blok	Statistik dan parameter proses
training_curves.html	Analisis eksperimen	Kurva metrik pelatihan dan validasi
model_metadata.json	Pelacakan model	Versi model, dataset, dan konfigurasi


Nama file di atas berasal dari rancangan awal. Program dapat menghasilkan nama berbeda sesuai konfigurasi implementasi.
Metadata yang Disarankan
Setiap hasil analisis idealnya menyimpan:
- ID proses;
- tanggal dan waktu pemrosesan;
- ID blok atau area;
- sumber citra;
- CRS sumber dan CRS keluaran;
- ukuran piksel atau resolusi spasial jika tersedia;
- versi aplikasi;
- versi model;
- konfigurasi utama;
- jumlah tile yang diproses;
- jumlah prediksi;
- jumlah data yang ditolak;
- status validasi;
- catatan keterbatasan.
Contoh Struktur Fitur GeoJSON
Berikut adalah contoh bentuk data ilustratif, bukan keluaran yang dijamin sama dengan program:
{
  "type": "Feature",
  "properties": {
    "tree_id": "A01-T0001",
    "health_label": "Early Stress",
    "confidence": 0.82,
    "review_status": "pending",
    "model_version": "0.1.0"
  },
  "geometry": {
    "type": "Point",
    "coordinates": [
      95.000000,
      5.000000
    ]
  }
}
Koordinat contoh di atas hanya placeholder. Jangan menggunakannya sebagai lokasi kebun nyata.
🛠️ Tech Stack
Lapisan	Teknologi dalam rancangan	Peran
Bahasa	Rust, Cargo workspace	Bahasa implementasi dan manajemen proyek
Deep learning	Burn	Tensor, model, optimisasi, dan pelatihan
GPU	WGPU backend melalui Burn	Akselerasi GPU sesuai dukungan perangkat
Model storage	SafeTensors	Penyimpanan bobot model
Data	Apache Arrow / Parquet	Representasi kolumnar dan penyimpanan dataset
GIS	GeoTIFF, GeoJSON, affine transform	Raster, geometri, dan pertukaran data spasial
Spatial index	R-Tree melalui rstar	Pencarian kandidat spasial
CLI	Clap	Parsing argumen command line
Async runtime	Tokio	Operasi asynchronous bila diperlukan
Logging	tracing	Logging terstruktur
Peta web	Leaflet dan tile provider yang sesuai	Visualisasi peta interaktif


Catatan Kompatibilitas GPU
WGPU menyediakan abstraksi lintas API grafis, tetapi ketersediaan akselerasi bergantung pada sistem operasi, driver, fitur GPU, versi backend, dan konfigurasi crate. Jangan menjanjikan bahwa seluruh GPU akan berjalan pada kecepatan yang sama atau bahwa setiap mesin dapat menggunakan backend GPU.

Sediakan dan uji mode CPU sebagai fallback bila proyek membutuhkannya. Pesan error harus menjelaskan backend yang dipilih dan alasan fallback tanpa menampilkan informasi sensitif.
Mengapa Rust?
Rust dipilih untuk pengembangan aplikasi sistem yang membutuhkan tipe data eksplisit, pengelolaan memori yang ketat, konkurensi yang aman pada level bahasa, dan ekosistem tooling Cargo. Penggunaan Rust tidak otomatis membuat aplikasi bebas bug atau bebas kerentanan. Validasi input, pengujian, review dependensi, dan desain keamanan tetap wajib.
💻 Persyaratan Sistem
Persyaratan akhir mengikuti ukuran citra, ukuran batch, model, dan backend yang digunakan. Daftar berikut adalah panduan awal, bukan spesifikasi minimum yang telah diuji untuk semua kondisi.
Perangkat Lunak
- Rust toolchain dan Cargo yang kompatibel dengan Cargo.toml serta Cargo.lock.
- Git untuk mengambil dan mengelola source code.
- C++ linker/build tools pada platform yang membutuhkannya.
- Driver GPU yang sesuai jika backend GPU akan digunakan.
- Browser modern untuk membuka peta HTML dan laporan visual.
- QGIS atau perangkat GIS lain untuk memeriksa GeoJSON.
Draft awal menyebut Rust 1.80+. Versi minimum yang benar harus mengikuti nilai rust-version di Cargo.toml dan kompatibilitas versi dependensi yang dikunci. Jangan menaikkan atau menurunkan toolchain tanpa menjalankan rangkaian pengujian.
Windows
- Windows 10/11 64-bit.
- Visual Studio Build Tools dengan workload C++ bila dibutuhkan linker MSVC.
- Driver grafis yang sesuai dengan backend pilihan.
Linux
- Distribusi Linux modern.
- Toolchain C/C++ dan paket sistem yang diperlukan oleh crate.
- Driver Vulkan atau backend GPU yang sesuai jika menggunakan GPU.
Perangkat Keras
- CPU modern untuk parsing, I/O, dan fallback CPU.
- RAM sesuai ukuran raster dan batch.
- GPU diskrit atau terintegrasi yang kompatibel bila akselerasi GPU diperlukan.
- Penyimpanan dengan ruang yang cukup untuk citra mentah, tile, cache, bobot, dan hasil.
Jangan mengasumsikan kebutuhan RAM atau VRAM hanya dari luas hektare. Resolusi citra, jumlah kanal, tipe data, ukuran tile, dan batch size sangat memengaruhi kebutuhan memori.
⚙️ Instalasi
1. Clone Repository
git clone https://github.com/kyyyyyykyyy/arborsight.git
cd arborsight
Pastikan alamat repositori masih benar dan dapat diakses. Jika repositori dipindahkan atau bersifat privat, gunakan URL resmi yang diberikan pemilik repositori.
2. Periksa Struktur Proyek
cargo metadata --no-deps --format-version 1
Perintah tersebut membantu memeriksa metadata workspace. Jika gagal, periksa keberadaan Cargo.toml dan konfigurasi workspace.
3. Periksa Toolchain
rustc --version
cargo --version
rustup show
Gunakan versi toolchain yang ditetapkan oleh proyek. Jika repositori menyediakan rust-toolchain.toml, ikuti konfigurasi tersebut.
4. Ambil Dependensi Secara Terkendali
cargo fetch --locked
Opsi --locked membantu memastikan Cargo tidak mengubah resolusi dependensi terhadap lockfile yang tersedia. Pastikan Cargo.lock memang disertakan dan dikelola dalam repositori aplikasi.
5. Build
cargo build --workspace --locked
Untuk build release:
cargo build --workspace --release --locked
Jika workspace belum lengkap atau ada crate yang belum dibuat, proses build dapat gagal. README ini tidak mengklaim bahwa build telah berhasil pada semua platform.
6. Jalankan Pemeriksaan Kode
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
Sesuaikan opsi lint dengan kebijakan proyek. Jangan menghapus peringatan hanya untuk membuat pipeline terlihat hijau; tinjau penyebabnya.
🔧 Konfigurasi
File .env
Gunakan .env.example sebagai template, lalu buat .env lokal pada mesin pengembang. File .env yang berisi rahasia tidak boleh masuk Git.

Contoh template:
# Salin file ini menjadi .env dan isi hanya pada mesin lokal.
# Jangan isi token asli pada file yang akan di-commit.

KAGGLE_API_TOKEN=
ARBORSIGHT_GPU_PREFERENCE=auto
ARBORSIGHT_MAX_RAM_MB=4096
RUST_LOG=info
Nama variabel di atas mengikuti draft awal dan perlu dicocokkan dengan parser konfigurasi aktual. Jangan menganggap KAGGLE_API_TOKEN otomatis dikenali oleh setiap versi atau metode autentikasi Kaggle; gunakan mekanisme resmi yang didukung oleh adapter yang benar-benar diterapkan.
File .gitignore
Tambahkan sekurang-kurangnya pola berikut dan sesuaikan dengan kebutuhan repositori:
# Secrets and local configuration
.env
.env.*
!.env.example
*.pem
*.key
secrets/

# Rust build output
/target/

# Raw and processed data
/data/raw/
/data/interim/
/data/processed/
/outputs/
/models/*.safetensors

# Local caches and temporary files
.cache/
.tmp/
*.tmp
*.log

# Editor and operating system files
.vscode/
.idea/
.DS_Store
Thumbs.db
Jangan mengabaikan file konfigurasi contoh atau file kecil yang memang diperlukan untuk menjalankan pengujian. Tinjau pola .gitignore agar tidak tanpa sengaja menyembunyikan file source penting.
Contoh arborsight.toml
[application]
name = "ArborSight-GeoAI"
log_level = "info"

[processing]
tile_width = 128
tile_height = 128
overlap = 16
max_ram_mb = 4096

[model]
# Isi path dengan bobot yang telah diverifikasi.
weights = "models/convnext_spectral_best.safetensors"
confidence_threshold = 0.50

[spatial]
# Angka berikut hanya placeholder konfigurasi.
# Ganti dengan parameter resmi dari survei atau rujukan agronomi.
target_sph = 136.0
plant_spacing_m = 9.0

[export]
format = ["geojson", "csv", "json", "html"]
obfuscate_coordinates = false
Nilai target_sph, plant_spacing_m, ukuran tile, threshold, dan pilihan format pada contoh ini adalah nilai ilustratif. Nilai tersebut bukan standar agronomi atau konfigurasi optimal yang dijamin.
🚀 Panduan CLI
Perintah di bagian ini mempertahankan nama subcommand dari draft awal. Jalankan --help pada binary proyek untuk memastikan perintah dan flag sesuai implementasi yang tersedia.
cargo run --release -- --help
1. Ingest Dataset
Draft awal mengusulkan subcommand ingest:
cargo run --release -- ingest \
  --dataset "abdallahalidev/plantvillage-dataset"
Alternatif untuk arsip lokal, apabila flag --zip memang tersedia:
cargo run --release -- ingest --zip "data/raw/dataset.zip"
Sebelum ingestion, pastikan lisensi dataset mengizinkan penggunaan yang direncanakan dan proses ekstraksi menerapkan pemeriksaan keamanan.
2. Melatih Model
Contoh berikut mengikuti rancangan awal:
cargo run --release -- train \
  --dataset "data/processed/dataset.parquet" \
  --max-samples 30000 \
  --epochs 25 \
  --batch-size 32 \
  --lr 0.0012
Pastikan command menerima parameter tersebut. Simpan konfigurasi pelatihan dan laporan evaluasi bersama hasil eksperimen.
3. Menganalisis Citra
Contoh berikut mengikuti rancangan awal:
cargo run --release -- analyze \
  --image "data/raw/kebun.tif" \
  --block-id "BLOK-A01" \
  --classifier-weights "models/convnext_spectral_best.safetensors"
Untuk citra tanpa georeferensi, jalankan hanya pada mode yang secara eksplisit mendukung koordinat lokal. Jangan mengekspor koordinat tersebut sebagai GPS.
4. Menjalankan Demo
cargo run --release -- demo
Draft awal menyebut demo simulasi blok seluas 4,00 Ha dengan pola Mata Lima. Pastikan keluaran demo diberi tanda SIMULASI sehingga tidak disalahartikan sebagai hasil survei kebun nyata.
5. Memeriksa Opsi yang Tersedia
cargo run --release -- ingest --help
cargo run --release -- train --help
cargo run --release -- analyze --help
cargo run --release -- demo --help
Jika subcommand atau flag belum tersedia, hapus atau ubah dokumentasi terkait setelah implementasi dikonfirmasi.
🧪 Contoh Workflow
Workflow A — Uji Citra Lokal
1. Pilih satu citra kecil yang boleh digunakan untuk pengujian.
2. Pastikan file tidak memuat data sensitif yang tidak diperlukan.
3. Periksa ukuran, kanal, dan metadata.
4. Jalankan mode analisis yang sesuai.
5. Periksa hasil prediksi secara visual.
6. Bandingkan koordinat dan kelas dengan anotasi acuan.
7. Simpan catatan versi model dan konfigurasi.
Workflow B — Analisis GeoTIFF
1. Pastikan file GeoTIFF memiliki CRS yang valid.
2. Periksa transformasi affine dan resolusi spasial.
3. Pastikan batas blok berada dalam CRS yang sama atau telah direproyeksi.
4. Jalankan tiling dengan parameter yang tercatat.
5. Jalankan inferensi.
6. Gabungkan deteksi pada overlap.
7. Jalankan analisis spasial.
8. Ekspor GeoJSON.
9. Buka GeoJSON di QGIS dan periksa posisi terhadap citra dasar.
10. Dokumentasikan perbedaan atau anomali.
Workflow C — Pelatihan Model
1. Validasi dataset dan lisensinya.
2. Periksa distribusi label.
3. Pisahkan data berdasarkan grup atau lokasi untuk mencegah leakage.
4. Jalankan pelatihan dengan seed yang dicatat.
5. Simpan checkpoint terbaik berdasarkan metrik validasi.
6. Evaluasi hanya sekali pada test set yang tidak digunakan untuk pemilihan model.
7. Tinjau precision, recall, F1-score, confusion matrix, dan contoh kesalahan.
8. Buat model card.
9. Simpan artefak dan manifest.
📊 Evaluasi Model dan Benchmark
Angka yang Tercantum pada Draft Awal
Draft sumber menyebut angka berikut. Angka ini dipertahankan sebagai laporan awal dari dokumen, bukan dinyatakan sebagai benchmark yang telah diverifikasi secara independen.
Metrik	Nilai dalam draft	Status dokumentasi
Total sampel yang digunakan	30.000 gambar	Perlu manifest dataset
Jumlah data yang disebut tersedia	162.916 gambar valid	Perlu metode validasi dan sumber versi
Train / test	24.000 / 6.000	Perlu bukti split dan pencegahan leakage
Best test accuracy	90,58%	Perlu log eksperimen dan definisi test set
Best test loss	0,2634	Perlu jenis loss dan konfigurasi evaluasi
Generalization gap	0,0276	Perlu definisi matematis yang konsisten
Latensi analisis spasial	sekitar 13 ms	Perlu spesifikasi hardware dan batas pengukuran


Agar angka tersebut dapat dipublikasikan sebagai hasil eksperimen, lampirkan setidaknya:
- commit atau tag source code;
- konfigurasi eksperimen;
- identitas dan versi dataset;
- seed dan strategi split;
- jenis GPU, CPU, RAM, dan sistem operasi;
- versi Rust, Burn, WGPU, dan dependensi utama;
- jumlah warm-up dan pengulangan benchmark;
- definisi bagian pipeline yang diukur;
- log atau laporan evaluasi;
- confusion matrix dan metrik per kelas.
Catatan Generalization Gap
Istilah generalization gap perlu didefinisikan dengan tegas. Jika angka 0,0276 merupakan selisih train loss dan test loss, tuliskan rumus dan titik checkpoint yang dipakai. Jika yang dibandingkan adalah validation loss dan test loss, sebutkan secara eksplisit. Jangan menggunakan istilah tersebut tanpa menjelaskan metrik pembanding.
Metrik yang Disarankan
Metrik	Tujuan
Accuracy	Proporsi prediksi yang benar secara keseluruhan
Precision	Ketepatan prediksi positif pada tiap kelas
Recall	Kemampuan menemukan sampel suatu kelas
F1-score	Keseimbangan precision dan recall
Confusion matrix	Memahami pola kesalahan antar-kelas
Macro F1	Membandingkan kelas dengan bobot setara
Weighted F1	Memperhitungkan jumlah sampel tiap kelas
Inference latency	Waktu inferensi dengan protokol pengukuran jelas
Throughput	Jumlah tile atau gambar per satuan waktu
Peak memory	Puncak pemakaian RAM/VRAM


Protokol Benchmark yang Disarankan
- Pisahkan waktu pembacaan file, decoding, tiling, inferensi, analisis spasial, dan ekspor.
- Lakukan warm-up sebelum pengukuran GPU.
- Ulangi pengukuran beberapa kali dan laporkan median serta variasi.
- Catat batch size dan ukuran citra.
- Laporkan apakah pengukuran mencakup transfer CPU-GPU.
- Jangan membandingkan hasil dari hardware yang berbeda tanpa menjelaskan perbedaannya.
- Gunakan dataset uji yang sama dan tidak dipakai untuk tuning.
🔐 Keamanan dan Privasi
Keamanan merupakan proses berkelanjutan. Rust, SafeTensors, checksum, dan WGPU dapat menjadi bagian dari desain, tetapi tidak menjamin aplikasi bebas kerentanan. Bagian ini menetapkan kontrol minimum yang perlu diterapkan dan diverifikasi.
1. Pengelolaan Rahasia dan API Token
- Jangan menulis token Kaggle, password, private key, atau credential ke source code.
- Jangan menaruh token pada README, issue, screenshot, log, atau contoh command yang akan dipublikasikan.
- Simpan rahasia pada environment lokal atau secret manager yang sesuai.
- Masukkan .env ke .gitignore.
- Sediakan .env.example tanpa nilai rahasia.
- Gunakan token dengan hak akses seminimal mungkin.
- Rotasi token segera jika pernah terunggah ke repository atau dibagikan melalui kanal yang tidak aman.
- Jangan mengirim token melalui argumen CLI apabila dapat terlihat pada daftar proses atau riwayat shell.
- Redaksi nilai rahasia dari error dan log.
Jika token pernah masuk Git, menghapusnya dari commit terbaru tidak cukup. Credential harus dicabut atau dirotasi terlebih dahulu, lalu riwayat repository ditangani sesuai prosedur.
2. Proteksi ZIP Slip dan Arsip Berbahaya
Modul ingestion harus memperlakukan arsip sebagai input yang tidak tepercaya.

Kontrol minimum:
- Tolak path absolut.
- Tolak entri yang mengandung traversal seperti ../ setelah normalisasi path.
- Pastikan hasil canonical path tetap berada di dalam direktori ekstraksi.
- Periksa symlink dan hard link sesuai kebijakan.
- Batasi jumlah entri arsip.
- Batasi ukuran total hasil ekstraksi.
- Batasi rasio kompresi untuk mengurangi risiko archive bomb.
- Batasi panjang nama file dan kedalaman direktori.
- Jangan mengeksekusi konten arsip.
- Ekstrak ke direktori sementara yang terisolasi.
- Hapus direktori sementara setelah proses selesai atau gagal.
Pemeriksaan path harus dilakukan sebelum file ditulis. Jangan mengandalkan pemeriksaan string sederhana tanpa normalisasi path yang benar.
3. Validasi Input dan Batas Sumber Daya
Citra berukuran sangat besar dapat menghabiskan RAM, VRAM, atau waktu komputasi. Batasi ukuran file, dimensi raster, jumlah kanal, ukuran tile, batch size, dan total data hasil ekstraksi.

Periksa juga:
- ekstensi dan format file yang benar-benar didukung;
- header dan metadata file;
- dimensi negatif atau tidak masuk akal;
- nilai nodata dan nilai non-finite;
- overflow saat menghitung ukuran buffer;
- panjang string dan jumlah fitur;
- batas waktu untuk operasi I/O;
- pembatalan proses yang tidak lagi diperlukan.
Jangan mempercayai Content-Type atau ekstensi sebagai satu-satunya validasi format.
4. Integritas Dataset
SHA-256 dapat digunakan untuk memeriksa apakah file berubah dibanding checksum acuan. Namun, checksum tidak membuktikan bahwa sumber file terpercaya. Untuk dataset publik, simpan asal data, lisensi, versi, waktu pengambilan, dan checksum bersama manifest.

Jika sumber menyediakan checksum resmi, bandingkan dengan nilai tersebut. Jika membuat checksum sendiri, catat bahwa checksum tersebut hanya menjadi identitas file yang diunduh.
5. Keamanan Model dan SafeTensors
- Verifikasi sumber model sebelum memuat bobot.
- Cocokkan bentuk tensor dengan arsitektur dan versi model.
- Batasi ukuran file model.
- Hitung checksum artefak model.
- Simpan metadata model dan laporan evaluasi.
- Jangan memuat file model dari sumber tak dikenal hanya karena ekstensi file terlihat benar.
- Pisahkan bobot eksperimen dari bobot yang digunakan untuk produksi.
- Jangan mengklaim bobot telah tervalidasi sebelum uji integritas dan kompatibilitas dilakukan.
Format SafeTensors dirancang untuk penyimpanan tensor dengan karakteristik keamanan tertentu, tetapi tidak menghilangkan risiko dari file yang tidak tepercaya, dependensi yang rentan, atau implementasi pemuatan yang salah.
6. Privasi Koordinat dan Data Perkebunan
Koordinat kebun, batas blok, dan lokasi tanaman dapat merupakan informasi bisnis atau operasional yang sensitif.
- Ekspor hanya atribut yang dibutuhkan penerima.
- Hindari menulis koordinat presisi ke log umum.
- Batasi akses ke file mentah dan hasil analisis.
- Gunakan penyamaran koordinat hanya ketika sesuai dengan tujuan distribusi.
- Dokumentasikan metode dan tingkat perubahan koordinat.
- Jangan menyebut obfuscation sebagai anonimisasi kuat tanpa analisis risiko.
- Jangan mengunggah data kebun ke layanan peta pihak ketiga tanpa memeriksa kebijakan privasi dan persetujuan yang diperlukan.
Flag --obfuscate yang disebut pada draft awal harus diperlakukan sebagai fitur yang perlu diuji. Penyamaran koordinat dapat mengurangi presisi lokasi, tetapi belum tentu menghilangkan risiko identifikasi area.
7. Logging yang Aman
Log sebaiknya memuat ID proses, tahapan, durasi, jumlah objek, dan kode error. Hindari menulis token, isi .env, path privat, koordinat presisi, atau data citra mentah ke log.

Gunakan level log secara konsisten:
Level	Penggunaan
error	Proses gagal dan membutuhkan perhatian
warn	Data atau kondisi tidak ideal tetapi masih ditangani
info	Ringkasan proses yang relevan
debug	Detail debugging tanpa rahasia
trace	Informasi sangat rinci untuk debugging lokal


8. Keamanan Peta HTML
Jika aplikasi menghasilkan HTML:
- jangan menyisipkan token atau credential ke dalam HTML;
- sanitasi teks yang berasal dari input pengguna;
- hindari innerHTML untuk konten tidak tepercaya pada komponen web;
- gunakan sumber library yang diketahui dan versi yang dipin;
- periksa kebijakan penggunaan tile provider;
- beri tahu pengguna bila peta membutuhkan koneksi eksternal;
- hindari memuat koordinat sensitif ke layanan pihak ketiga tanpa izin.
9. Keamanan Dependensi Rust
- Komit Cargo.lock untuk aplikasi.
- Tinjau perubahan dependensi sebelum merge.
- Gunakan cargo audit untuk memeriksa advisori RustSec.
- Gunakan cargo deny untuk meninjau lisensi, sumber crate, advisori, dan kebijakan dependensi.
- Hindari dependensi Git yang tidak dipin ke commit atau tag yang diketahui.
- Perbarui dependensi secara terencana dan jalankan test suite setelah pembaruan.
- Tinjau dependensi native dan driver di luar Cargo juga.
Contoh perintah pemeriksaan:
cargo install --locked cargo-audit
cargo audit

cargo install --locked cargo-deny
cargo deny init
cargo deny check
Perintah instalasi di atas memasang tool audit pada mesin pengembang. Dalam CI, gunakan versi tool yang dipin dan proses pembaruan yang dikendalikan.
10. Risiko GPU dan Komponen Native
Backend GPU bergantung pada driver dan komponen native yang berada di luar kendali crate aplikasi. Gunakan driver resmi dari vendor perangkat, jaga sistem operasi tetap diperbarui, dan sediakan fallback CPU jika memungkinkan.

Jangan menganggap penggunaan WGPU membuat seluruh lingkungan GPU otomatis aman. Kerentanan pada driver, sistem operasi, decoder citra, atau library native tetap dapat memengaruhi aplikasi.
11. Checklist Sebelum Rilis
- [ ] Tidak ada token atau credential di source code.
- [ ] .env dan data mentah tidak ikut ter-commit.
- [ ] Ekstraksi arsip diuji terhadap path traversal.
- [ ] Ukuran file, dimensi raster, dan batas memori diterapkan.
- [ ] Input geospasial tanpa CRS ditangani secara eksplisit.
- [ ] Log tidak memuat rahasia atau koordinat sensitif.
- [ ] Artefak model diverifikasi sumber dan checksum-nya.
- [ ] cargo audit sudah dijalankan.
- [ ] cargo deny check sudah dijalankan.
- [ ] cargo fmt, cargo clippy, dan test suite lulus.
- [ ] Lisensi dependency dan dataset telah diperiksa.
- [ ] Hasil analisis diberi label kandidat dan ditinjau manusia.
- [ ] Benchmark memiliki protokol dan spesifikasi hardware.
- [ ] File SECURITY.md tersedia dengan jalur pelaporan kerentanan.
🧪 Pengujian dan Quality Gate
Unit Test
Uji fungsi yang memiliki hasil deterministik, misalnya:
- parsing konfigurasi;
- validasi parameter tile;
- transformasi affine;
- penanganan nodata;
- rumus indeks RGB;
- perhitungan luas dan SPH;
- validasi koordinat;
- deduplikasi prediksi;
- serialisasi dan deserialisasi keluaran.
Integration Test
Uji interaksi antar-modul menggunakan fixture kecil yang tidak memuat data sensitif:
- GeoTIFF uji dengan CRS diketahui;
- citra tanpa georeferensi;
- arsip ZIP normal;
- arsip ZIP dengan path traversal;
- model kecil yang memang disediakan untuk testing;
- dataset dengan label tidak valid;
- keluaran GeoJSON yang dapat dibuka kembali.
Regression Test
Simpan input dan hasil acuan yang boleh didistribusikan. Setiap perubahan model atau geometri harus dibandingkan dengan hasil sebelumnya untuk mendeteksi perubahan tak terduga.
Quality Gate yang Disarankan
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo audit
cargo deny check
Quality gate ini hanya contoh. Perintah yang memerlukan tool eksternal harus dipasang pada lingkungan CI terlebih dahulu.
📈 Monitoring, Logging, dan Troubleshooting
Informasi Proses yang Layak Dicatat
- ID proses dan ID blok;
- sumber citra dalam bentuk ID atau nama yang telah disanitasi;
- waktu mulai dan selesai;
- jumlah tile dibuat dan diproses;
- jumlah tile gagal;
- jumlah prediksi sebelum dan sesudah deduplikasi;
- jumlah fitur yang diekspor;
- backend komputasi yang digunakan;
- versi aplikasi dan model;
- penggunaan memori jika tersedia.
Troubleshooting
Gejala	Kemungkinan penyebab	Pemeriksaan awal
Build gagal	Toolchain atau dependensi tidak kompatibel	Periksa rust-version, Cargo.lock, dan pesan Cargo
GPU tidak tersedia	Driver atau backend tidak cocok	Periksa driver dan coba backend CPU
RAM habis	Raster, tile, atau batch terlalu besar	Kecilkan batch dan gunakan tiling
Hasil bergeser di peta	CRS atau affine transform salah	Periksa metadata raster dan reproyeksi
Banyak deteksi ganda	Overlap tile atau NMS tidak sesuai	Periksa koordinat tile dan ambang deduplikasi
Banyak titik kosong palsu	Deteksi tajuk lemah atau grid tidak sesuai	Periksa anotasi, orientasi baris, dan toleransi
Klasifikasi tidak stabil	Domain shift atau pencahayaan berubah	Evaluasi data lintas lokasi dan sensor
ZIP ditolak	Arsip tidak valid atau melampaui batas	Periksa manifest dan batas ekstraksi
Peta HTML tidak tampil	Koneksi atau tile provider bermasalah	Periksa browser dan kebijakan provider


Kode Error
Gunakan kode error yang stabil untuk kategori utama, seperti INVALID_INPUT, UNSUPPORTED_FORMAT, MISSING_CRS, MODEL_LOAD_FAILED, RESOURCE_LIMIT, EXPORT_FAILED, dan DEPENDENCY_ERROR. Pesan untuk pengguna harus menjelaskan tindakan berikutnya tanpa membocorkan rahasia internal.
⚖️ Keterbatasan Sistem
1. Keterbatasan RGB. Fitur RGB dapat membantu analisis visual tetapi tidak memberikan pengukuran langsung kandungan klorofil atau diagnosis patogen.
2. Keterbatasan domain dataset. Dataset daun tanaman tidak otomatis mewakili citra tajuk sawit dari drone atau satelit.
3. Keterbatasan georeferensi. PNG dan JPEG biasa tidak memiliki koordinat GPS bawaan.
4. Keterbatasan deteksi tajuk. Kanopi bertumpuk, bayangan, resolusi rendah, dan kondisi citra dapat mengurangi akurasi deteksi.
5. Keterbatasan pola tanam. Grid matematis dapat berbeda dari kondisi penanaman aktual di lapangan.
6. Keterbatasan klasterisasi. Klaster spasial tidak membuktikan hubungan sebab-akibat atau penyebaran penyakit.
7. Keterbatasan performa. Hasil benchmark berubah bergantung pada perangkat keras, ukuran data, batch, dan konfigurasi.
8. Keterbatasan keamanan. Pemeriksaan keamanan mengurangi risiko tetapi tidak menjamin sistem bebas kerentanan.
🗺️ Roadmap
Roadmap berikut adalah usulan tahapan pengembangan, bukan pernyataan bahwa seluruh pekerjaan sudah selesai.
Phase 1 — Fondasi Proyek
- [ ] Memastikan Cargo workspace dapat dibangun.
- [ ] Menetapkan skema konfigurasi dan error.
- [ ] Menambahkan contoh input yang aman untuk pengujian.
- [ ] Menetapkan .gitignore dan .env.example.
- [ ] Menambahkan test dasar dan CI.
Phase 2 — Data dan Geospasial
- [ ] Validasi format dan metadata raster.
- [ ] Implementasi tiling dengan batas memori.
- [ ] Uji affine transform menggunakan fixture.
- [ ] Penanganan CRS dan reproyeksi.
- [ ] Ekspor GeoJSON yang dapat diverifikasi di QGIS.
Phase 3 — Computer Vision
- [ ] Menetapkan pedoman anotasi tajuk.
- [ ] Menyiapkan dataset domain perkebunan.
- [ ] Melatih detektor tajuk.
- [ ] Mengevaluasi klasifikasi per kelas.
- [ ] Menambahkan model card dan versioning model.
Phase 4 — Spatial Analytics
- [ ] Membentuk grid tanam dari parameter lapangan.
- [ ] Menguji toleransi kandidat titik kosong.
- [ ] Menambahkan analisis klaster dengan CRS yang tepat.
- [ ] Menyediakan status review manusia.
Phase 5 — Keamanan dan Rilis
- [ ] Audit dependensi dan lisensi.
- [ ] Uji ZIP Slip dan batas sumber daya.
- [ ] Review privasi koordinat.
- [ ] Menyusun SECURITY.md.
- [ ] Membuat release checklist dan catatan perubahan.
🤝 Kontribusi
Kontribusi dipersilakan melalui issue atau pull request setelah kebijakan kontribusi proyek ditetapkan.
Alur Kontribusi
1. Baca dokumentasi dan batasan keamanan.
2. Buat branch terpisah untuk perubahan.
3. Jelaskan tujuan perubahan dan dampaknya.
4. Tambahkan atau perbarui test yang relevan.
5. Jalankan formatter, linter, test, dan pemeriksaan dependensi.
6. Pastikan tidak ada credential, data pribadi, atau dataset tanpa izin di commit.
7. Buat pull request dengan ringkasan, cara uji, dan bukti hasil.
Standar Pull Request
Pull request yang baik menjelaskan:
- masalah yang diperbaiki;
- solusi yang diterapkan;
- modul yang terdampak;
- perubahan skema atau konfigurasi;
- risiko kompatibilitas;
- test yang dijalankan;
- perubahan benchmark jika ada;
- perubahan dokumentasi.
Jangan menyertakan citra kebun, koordinat, atau data operasional sensitif dalam issue publik. Gunakan fixture sintetis atau data yang telah mendapat izin.
📜 Lisensi dan Atribusi Data
Draft awal menampilkan badge lisensi MIT. Pastikan file LICENSE benar-benar tersedia dan berisi teks lisensi yang dipilih sebelum badge lisensi dipublikasikan sebagai klaim resmi.

Lisensi source code dan lisensi dataset adalah dua hal berbeda. Lisensi MIT pada kode tidak otomatis memberikan hak untuk mendistribusikan dataset, citra drone, model hasil pelatihan, peta, atau data kebun.

Sebelum membagikan artefak, periksa:
- lisensi setiap dataset;
- batas redistribusi citra;
- izin penggunaan data lokasi;
- lisensi model pretrained;
- lisensi library dan tile provider;
- hak publikasi hasil analisis.
📚 Referensi Teknis
Referensi berikut merupakan titik awal dokumentasi teknis. Periksa versi dan ketentuan terbaru saat implementasi.
- Rust — Getting Started
- The Cargo Book
- Cargo build dan opsi --locked
- Burn Documentation
- Burn — Getting Started
- WGPU Documentation
- SafeTensors Documentation
- Apache Arrow
- Apache Parquet
- GeoJSON Specification (RFC 7946)
- OGC GeoTIFF Standard
- RustSec Advisory Database
- cargo-audit
- cargo-deny
- GitHub Dependabot Documentation
👨‍💻 Pengembang
<div align="center">Muhamad Adzky Maulana
Developer — ArborSight-GeoAI

Systems Engineering · Spatial GeoAI · Computer Vision · Rust Development
<a href="https://github.com/kyyyyyykyyy">
  <img src="https://img.shields.io/badge/GitHub-@kyyyyyykyyy-181717?style=for-the-badge&logo=github" alt="GitHub profile" />
</a></div>🌿 Catatan Penggunaan
ArborSight-GeoAI dikembangkan sebagai alat bantu analisis. Pengguna bertanggung jawab memastikan bahwa data yang diproses diperoleh secara sah, konfigurasi sesuai dengan kondisi lapangan, dan keluaran ditinjau sebelum digunakan untuk keputusan operasional.

Hasil klasifikasi bukan diagnosis agronomi. Hasil spasial bukan bukti penyebab penyakit. Hasil simulasi bukan hasil survei lapangan.
<div align="center"><img src="https://capsule-render.vercel.app/api?type=waving&color=0:10b981,55:065f46,100:0b1220&height=135&section=footer&animation=fadeIn" width="100%" alt="ArborSight-GeoAI animated footer" /><sub>Built with Rust, geospatial data, careful validation, and a commitment to responsible AI.</sub>
</div>