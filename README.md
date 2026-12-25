# Nova Downloader

**Nova Downloader** คือแอปพลิเคชันเดสก์ท็อปสำหรับ Windows 10/11 ที่พัฒนาด้วย **Rust + Tauri 2 + React + TypeScript + Tailwind CSS + SQLite + Tokio** สำหรับจัดการดาวน์โหลดวิดีโอส่วนตัวและสื่อที่ได้รับอนุญาต พร้อมเครื่องมือประมวลผลวิดีโอด้วย **FFmpeg Sidecar** โดยไม่บังคับให้ผู้ใช้ปลายทางต้องติดตั้ง Rust, Node.js, Python หรือ FFmpeg เอง

> **ข้อกำหนดการใช้งานอย่างถูกต้อง**: แอปพลิเคชันนี้ออกแบบมาเพื่อการดาวน์โหลดวิดีโอส่วนตัวและสื่อที่ได้รับอนุญาตเท่านั้น ระบบจะแสดงเฉพาะความละเอียดและรูปแบบที่มีอยู่จริง และจะบล็อกสื่อที่มีการป้องกัน DRM โดยอัตโนมัติ

---

## ความสามารถหลัก

- **วิเคราะห์และดาวน์โหลดสื่อจริง**: ดึงข้อมูล Thumbnail, ชื่อวิดีโอ, ชื่อช่อง, ความยาว และขนาดไฟล์โดยประมาณ พร้อมเลือกความละเอียดที่มีอยู่จริง (360p – 2160p) และรูปแบบไฟล์ (MP4, WebM, MP3, WAV)
- **จัดการคิวแบบ Asynchronous (Tokio Semaphore)**: ดาวน์โหลดหลายไฟล์พร้อมกัน, กำหนดจำนวนงานพร้อมกันสูงสุด, จำกัดแบนด์วิดท์, หยุดชั่วคราว (Pause) และดาวน์โหลดต่อ (Resume) ด้วยไฟล์ `.part`, ยกเลิก, ลองใหม่, ป้องกันงานซ้ำ และกู้คืนงานที่ค้างอยู่หลังรีสตาร์ทแอป
- **เครื่องมือวิดีโอ FFmpeg ครบชุด**:
  - แปลงรูปแบบวิดีโอ (MP4, WebM, MKV, MOV)
  - แยกไฟล์เสียง (MP3, WAV)
  - ตัดวิดีโอตามช่วงเวลา `HH:MM:SS`
  - ปรับสัดส่วนเป็นแนวตั้ง `9:16`, `1:1`, `16:9` พร้อมตัวเลือก **พื้นหลังเบลออัตโนมัติ (Blurred Background)**
  - บีบอัดขนาดวิดีโอด้วยค่า CRF
  - ตรวจจับ **Hardware Acceleration** อัตโนมัติ (NVIDIA NVENC, Intel QSV, AMD AMF) พร้อมสลับกลับไปใช้ CPU (`libx264`) อัตโนมัติหากฮาร์ดแวร์ไม่รองรับ
- **UI/UX ระดับมืออาชีพ**: โหมดมืดสไตล์ Linear / Raycast / Windows 11 Fluent Design, Custom Title Bar, รองรับภาษาไทย/อังกฤษ, ลากและวางลิงก์ (Drag & Drop), ตรวจจับ URL จากคลิปบอร์ดแบบขออนุญาตก่อน, และ System Tray สำหรับดาวน์โหลดเบื้องหลัง

---

## การเตรียมสภาพแวดล้อมสำหรับพัฒนาบน Windows 10/11 (PowerShell)

เปิด **Windows PowerShell (Run as Administrator)** แล้วรันคำสั่งต่อไปนี้เพื่อติดตั้งเครื่องมือพัฒนา:

```powershell
# 1. ติดตั้ง Visual Studio C++ Build Tools (จำเป็นสำหรับ Rust บน Windows)
winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

# 2. ติดตั้ง Rust (rustup + cargo)
winget install Rustlang.Rustup

# 3. ติดตั้ง Node.js LTS
winget install OpenJS.NodeJS.LTS

# 4. ตรวจสอบ WebView2 Runtime (ปกติมีมากับ Windows 11 แล้ว)
winget install Microsoft.EdgeWebView2Runtime
```

ปิดและเปิด PowerShell ใหม่ จากนั้นตรวจสอบเวอร์ชัน:

```powershell
rustc --version
cargo --version
node --version
npm --version
```

---

## การติดตั้ง Dependency และ Sidecar (`yt-dlp`, `ffmpeg`, `ffprobe`)

```powershell
# 1. เข้าไปในโฟลเดอร์โปรเจกต์
cd nova-downloader

# 2. ติดตั้งแพ็กเกจ Frontend
npm install

# 3. ดาวน์โหลดและตรวจ SHA-256 ของ yt-dlp, ffmpeg, ffprobe อัตโนมัติ
powershell -ExecutionPolicy Bypass -File .\scripts\setup-sidecars.ps1
```

> สคริปต์จะวางไฟล์ไบนารีที่ตรวจสอบ SHA-256 แล้วลงใน `src-tauri/binaries/` ด้วยชื่อมาตรฐานของ Tauri 2:
> - `yt-dlp-x86_64-pc-windows-msvc.exe`
> - `ffmpeg-x86_64-pc-windows-msvc.exe`
> - `ffprobe-x86_64-pc-windows-msvc.exe`

*(หมายเหตุ: ก่อน build จริง กรุณาวางไอคอนแอปใน `src-tauri/icons/` เช่น `icon.ico`, `32x32.png`, `128x128.png` หรือสร้างจากไฟล์ PNG ด้วยคำสั่ง `npx tauri icon path/to/logo.png`)*

---

## คำสั่งสำหรับการพัฒนา (Development)

```powershell
# รันแอปเต็มรูปแบบ (Vite + Rust + Tauri 2)
npm run tauri:dev

# ตรวจสอบ TypeScript
npm run lint
```

## คำสั่งรันการทดสอบอัตโนมัติ (Automated Tests)

```powershell
# ทดสอบ Frontend (Vitest)
npm test

# ทดสอบ Backend Rust (SQLite, URL Security, Metadata Parser, FFmpeg Fallback)
cd src-tauri
cargo test
```

## คำสั่งสร้างตัวติดตั้ง Windows NSIS Installer (Production Build)

```powershell
npm run tauri:build
```

ไฟล์ตัวติดตั้ง `.exe` แบบสมบูรณ์จะถูกสร้างไว้ที่:
`src-tauri/target/release/bundle/nsis/Nova Downloader_1.0.0_x64-setup.exe`

ผู้ใช้ Windows 10/11 สามารถดับเบิลคลิกติดตั้งและใช้งานได้ทันทีโดยไม่ต้องลง Rust, Node.js, Python หรือ FFmpeg เพิ่มเติม

---

## คู่มือแก้ไขปัญหา (Troubleshooting Guide)

1. **Error: `Sidecar binary not found` หรือ `yt-dlp` ทำงานไม่ได้**
   - รัน `.\scripts\setup-sidecars.ps1` อีกครั้งเพื่อดาวน์โหลดไฟล์และตรวจว่าชื่อไฟล์ลงท้ายด้วย `-x86_64-pc-windows-msvc.exe` อยู่ใน `src-tauri/binaries/`
2. **Compilation Error `link.exe not found` ระหว่าง `cargo build`**
   - ติดตั้ง workload **Desktop development with C++** ใน Visual Studio Installer แล้วรีสตาร์ทเครื่อง
3. **FFmpeg Hardware Acceleration (NVENC/QSV/AMF) ล้มเหลว**
   - อัปเดตไดรเวอร์การ์ดจอให้เป็นเวอร์ชันล่าสุด หรือปล่อยการตั้งค่าเป็น `Auto` ระบบจะสลับไปใช้ CPU (`libx264`) ให้อัตโนมัติ
4. **ไม่พบไฟล์หลังดาวน์โหลดเสร็จ**
   - ตรวจสอบโฟลเดอร์ปลายทางในหน้า **ตั้งค่า (Settings)** และหลีกเลี่ยงโฟลเดอร์ระบบที่ต้องใช้สิทธิ์ Administrator (เช่น `C:\Program Files`)

---

## สัญญาอนุญาตบุคคลที่สาม (Third-Party Licenses)

โปรดดูรายละเอียดข้อกำหนดสัญญาอนุญาตและการเผยแพร่ของ FFmpeg, yt-dlp, Tauri และไลบรารีทั้งหมดในไฟล์ [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md)
