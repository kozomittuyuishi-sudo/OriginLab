# ADES Mark I — Task 001: Local Machine Reconnaissance

**Report date:** 2026-12-25 (UTC)  
**Host:** `LAPTOP-E8MTFQVG`  
**Workspace:** `D:\Projects\OriginLab\ADES`  
**Scope:** Read-only hardware, operating-system, runtime, database, and resource baseline for ADES Mark I.  
**Execution constraints observed:** No installations, removals, updates, service starts/stops, system-setting changes, or credentials/environment-variable dumps. No ADES implementation work was performed.

## Verification legend

| Tag | Meaning |
|---|---|
| **[V]** | Verified by a direct read-only command or query in this session. |
| **[V-derived]** | Direct values converted or calculated from verified raw values. |
| **[A]** | Assumption, inference, or value supplied by the task brief rather than independently measured. |
| **[U]** | Command unavailable, permission denied, or did not complete. |
| **[N]** | Not measured. |

Where a value is point-in-time, that is noted. Free space and GPU memory can change immediately.

---

## 1. Executive summary

The machine matches the known ADES Mark I hardware profile:

- **CPU:** AMD Ryzen 7 7435HS, 8 physical cores / 16 logical processors, 4 MB L2 / 16 MB L3. **[V]**
- **Memory:** 24 GB installed as two 12 GB SODIMMs at 4800 MT/s; Windows reports 23.69 GiB total visible. **[V]**
- **GPU:** NVIDIA GeForce RTX 4050 Laptop GPU, 6141 MiB (6 GiB) VRAM, driver 621.47, CUDA UMD 13.5, compute capability 8.9. **[V]**
- **Storage:** one 512 GB WD SN5000S NVMe SSD, GPT, healthy/online. C: has about 23.81 GiB free (10.6%); D: has about 235.69 GiB free (94.6%). **[V]**
- **OS:** Windows 11 Home Single Language, 26H2, build 26300 (UBR 10251), 64-bit. **[V]** The registry `ProductName` value inconsistently says “Windows 10 Home Single Language”; the OS build and `Win32_OperatingSystem` caption identify Windows 11 26H2. **[V]**
- **Runtimes:** Rust/Cargo 1.100.0, Python 3.15.2 default with 3.14.7 and 3.12 via the `py` launcher, Node 22.23.4, npm 10.9.9, Git 2.55.0, .NET 9.0.19 runtime only (no SDK), MSVC Build Tools 2022 with linker, and `uv`. **[V]**
- **Databases:** no PostgreSQL, DuckDB, Neo4j, Redis, MySQL/MariaDB, MongoDB, SQL Server, Oracle, or other database server is installed or listening. SQLite exists only as the Python standard-library embedded engine (3.53.4); `redis` 5.3.1 and `SQLAlchemy` 2.0.59 are Python client/library packages. **[V]**
- **Docker/WSL:** Docker is not installed. WSL is not installed/configured: no registered distributions, no `wslservice`/`vmcompute` services, and `wsl --status` fails with a COM class error. **[V]**

**Overall feasibility:** The machine is well suited to Rust application development and moderate CPU-based local analytics. It is usable for Python research and small GPU-assisted experiments, but it is not a large-scale GPU-training or multi-heavy-database-workload machine. The main constraints are only about 23.8 GiB free on C:, 6 GiB GPU VRAM with about 4.74 GiB free after desktop/compositor use, a 50 W laptop GPU power cap, no Docker/WSL, no CUDA toolkit, and a sparse Python ML package set. No ADES implementation should begin until these constraints are explicitly accepted for the next research task.

---

## 2. Hardware inventory

### 2.1 CPU

| Property | Value | Status |
|---|---|---|
| Model | AMD Ryzen 7 7435HS | [V] |
| Manufacturer | AuthenticAMD | [V] |
| Physical cores | 8 | [V] |
| Logical processors | 16 | [V] |
| Max clock reported by WMI | 3100 MHz | [V] |
| L2 cache | 4096 KB (4 MB) | [V] |
| L3 cache | 16384 KB (16 MB) | [V] |
| Socket / architecture | FP7 / x64 (architecture code 9) | [V] |
| Firmware virtualization enabled | True | [V] |
| Boost clocks, package power, thermal limits under load | Not measured | [N] |

The 3100 MHz value is the WMI `MaxClockSpeed` report, which is commonly a base/maximum operating-clock field and not a sustained boost measurement. No load test or throttling assessment was performed.

### 2.2 Memory

| Property | Value | Status |
|---|---|---|
| Total physical memory | 25,439,199,232 bytes (23.69 GiB) | [V] |
| Windows visible physical memory | 24,842,968 KB (23.69 GiB) | [V] |
| Module 1 | 12,884,901,888 bytes (12 GiB), 4800 MT/s, Ramaxel, `RMSB3400KB06IVF-4800`, SODIMM, `DIMM 0`, `P0 CHANNEL A` | [V] |
| Module 2 | 12,884,901,888 bytes (12 GiB), 4800 MT/s, Ramaxel, `RMSB3400KB06IVF-4800`, SODIMM, `DIMM 0`, `P0 CHANNEL B` | [V] |
| Configuration | 2 × 12 GB, dual-channel indication from one module per channel | [V-derived] |
| Available memory (performance counter) | 12,383 MB (12.09 GiB) | [V] |
| Free physical memory (`Win32_OperatingSystem`) | 12,254,628 KB (11.69 GiB) | [V] |
| Commit charge | 16,431,845,376 bytes (15.30 GiB) | [V] |
| Commit limit | 27,049,811,968 bytes (25.19 GiB) | [V] |
| Pagefile | `C:\pagefile.sys`, 1536 MB allocated, 72 MB current usage reported | [V] |

“Available” and “free” are different Windows metrics: available includes standby/cache, while free physical memory is strictly free. The two values differ accordingly. Commit charge is not the same as current physical RAM usage.

### 2.3 GPU

| Property | Value | Status |
|---|---|---|
| GPU | NVIDIA GeForce RTX 4050 Laptop GPU | [V] |
| VRAM | 6141 MiB total (6.00 GiB) | [V] |
| VRAM used at snapshot | 1071 MiB (1.05 GiB) | [V] |
| VRAM free at snapshot | 4850 MiB (4.74 GiB) | [V] |
| Driver version | 621.47 (`nvidia-smi`); WMI also reports legacy string `32.0.16.2147` | [V] |
| CUDA UMD / supported CUDA runtime | 13.5 | [V] |
| Compute capability | 8.9 | [V] |
| VBIOS | 95.07.53.00.1f | [V] |
| Display / mode | 1920 × 1080, 60 Hz, WDDM | [V] |
| Idle power / limit | 2 W / 50 W at P8 | [V] |
| CUDA toolkit (`nvcc`) | Not installed / not on PATH | [U] |
| GPU utilization at snapshot | 28% idle reading, with desktop/compositor processes holding memory | [V] |

The 28% utilization is not a meaningful workload measurement; it reflects desktop/compositor activity. The VRAM figure is the important baseline: about 1.05 GiB was already in use by desktop processes, leaving about 4.74 GiB for application workloads at that moment.

### 2.4 Storage

| Device | Details | Status |
|---|---|---|
| Physical disk | WD PC SN5000S `SDEPMSJ-512G-1101` | [V] |
| Capacity | 512,110,190,592 bytes (476.94 GiB) | [V] |
| Interface / media | NVMe / SSD | [V] |
| Partition style | GPT | [V] |
| Health / operational status | Healthy / Online | [V] |
| Reliability counters | Access denied by `Get-StorageReliabilityCounter` | [U] |

Partition layout:

| Partition | Size | Type / drive |
|---|---:|---|
| System / EFI | 272,629,760 bytes (260 MiB) | System |
| MSR | 16,777,216 bytes (16 MiB) | Reserved |
| C: | 242,070,061,056 bytes (225.45 GiB) | Basic, NTFS, label `Windows-SSD` |
| D: | 267,650,072,576 bytes (249.27 GiB) | Basic, NTFS, label `New Volume` |
| Recovery | 2,097,152,000 bytes (1.95 GiB) | Recovery |

Volume free space:

| Volume | Size | Free | Free percentage |
|---|---:|---:|---:|
| C: | 242,070,056,960 bytes (225.45 GiB) | 25,564,250,112 bytes (23.81 GiB) | 10.6% |
| D: | 267,650,068,480 bytes (249.27 GiB) | 253,070,249,984 bytes (235.69 GiB) | 94.6% |
| WINRE recovery | 2,097,147,904 bytes (1.95 GiB) | 1,102,000,128 bytes (1.03 GiB) | 52.6% |

An earlier `Get-LogicalDisk` query reported C: free as 25,792,102,400 bytes (about 23.93 GiB), slightly different from the later `Get-Volume` value. Free space is point-in-time and can differ by metadata/reservation accounting. C: free space is the most constrained resource in this report.

### 2.5 Motherboard, system, and firmware

| Property | Value | Status |
|---|---|---|
| System manufacturer | LENOVO | [V] |
| System model | 83JC / LOQ 15ARP9 | [V] |
| Baseboard manufacturer | LENOVO | [V] |
| Baseboard product | `LNVNB161216` | [V] |
| Baseboard version | `SDK0T76485 WIN` | [V] |
| BIOS version | `PQCN31WW` | [V] |
| BIOS release date | 2026-07-09 | [V] |
| Firmware mode | UEFI | [V] |
| Hypervisor present | True | [V] |

The baseboard/system serial numbers were intentionally not included in this report.

### 2.6 Virtualization capabilities

| Capability | Result | Status |
|---|---|---|
| Firmware virtualization enabled | True | [V] |
| Hypervisor present | True | [V] |
| Virtualization-based security (VBS) status | 2 (enabled) | [V] |
| Security services running | {2} (HVCI) | [V] |
| Security services configured | {2} | [V] |
| Required security properties | {1} | [V] |
| HV Host Service (`hvhost`) | Running / Manual | [V] |
| Hyper-V Virtual Machine Management service (`vmms`) | Not present | [V] |
| WSL services (`wslservice`, `vmcompute`) | Not present | [V] |
| WSL optional-feature state | Requires elevation; not read | [U] |
| Hyper-V optional-feature state | Requires elevation; not read | [U] |

VBS/HVCI is enabled, which is a security-positive configuration but can impose small performance overhead. The presence of `hvhost` and the absence of `vmms` are consistent with VBS/HVCI rather than a full Hyper-V management stack. WSL and Hyper-V feature states could not be read without elevation; service and distribution checks nevertheless indicate WSL is not installed/configured.

---

## 3. Software inventory

### 3.1 Operating system and shell

| Property | Value | Status |
|---|---|---|
| Caption (`Win32_OperatingSystem`) | Microsoft Windows 11 Home Single Language | [V] |
| Version / build | 10.0.26300 / build 26300 | [V] |
| UBR | 10251 | [V] |
| Display version (registry) | 26H2 | [V] |
| Edition ID / installation type | `CoreSingleLanguage` / Client | [V] |
| Architecture | 64-bit | [V] |
| OS language | en-US | [V] |
| Install date | 2026-09-01 22:29:22 | [V] |
| Last boot | 2026-12-16 20:18:20 | [V] |
| Registry `ProductName` | “Windows 10 Home Single Language” — inconsistent with build/caption | [V] |
| PowerShell version | 5.1.26100.10248 (Desktop, CLR 4.0.30319.42000) | [V] |
| PowerShell 7 (`pwsh`) | Not installed / not on PATH | [U] |
| Execution policy | All scopes Undefined; effective default restricts script execution, which blocked `npm.ps1` | [V] |

The registry `ProductName` anomaly is recorded rather than silently corrected. The build (26300), display version (26H2), and `Win32_OperatingSystem` caption consistently point to Windows 11 26H2 Home Single Language.

### 3.2 WSL and optional Windows features

| Item | Result | Status |
|---|---|---|
| `wsl.exe` present | Yes (`C:\Windows\System32\wsl.exe`) | [V] |
| Registered WSL distributions (`HKCU:\...\Lxss`) | None | [V] |
| `wsl --status` | Fails with COM class not registered | [U] |
| `wsl -l -v` | Did not return within 120 s (hung) | [U] |
| `wslservice` / `vmcompute` services | Not present | [V] |
| `C:\Program Files\WSL` | Absent | [V] |
| `Microsoft-Windows-Subsystem-Linux` feature state | Requires elevation; not read | [U] |
| `VirtualMachinePlatform` feature state | Requires elevation; not read | [U] |
| `Microsoft-Hyper-V-All` feature state | Requires elevation; not read | [U] |
| `Microsoft-Windows-Hyper-V-Platform` feature state | Requires elevation; not read | [U] |

Conclusion: WSL is not installed/configured for use. The optional-feature states remain unverified because the read-only DISM query requires elevation.

### 3.3 Runtime environments

| Runtime / tool | Version / detail | Status |
|---|---|---|
| Rust | 1.100.0 (`0ef1bc386 2026-11-09`) | [V] |
| Cargo | 1.100.0 (`3acc79c0c 2026-11-05`) | [V] |
| Rustup toolchain | `stable-x86_64-pc-windows-msvc` active/default; rustup home `C:\Users\Bhuvan\.rustup` | [V] |
| Rust targets installed | `x86_64-pc-windows-msvc` only | [V] |
| Python default | 3.15.2 (`C:\Python315\python.exe`, MSC v.1951 64-bit) | [V] |
| Python alternatives via `py` | 3.14.7 and 3.12 (64-bit) | [V] |
| pip | 26.2.2 (Python 3.15) | [V] |
| SQLite library | 3.53.4 (Python standard library) | [V] |
| `uv` | Present at `C:\Users\Bhuvan\.local\bin\uv.exe` | [V] |
| Node.js | v22.23.4 | [V] |
| npm | 10.9.9 via `npm.cmd` | [V] |
| npm PowerShell script | Blocked by execution policy; `npm.cmd` works | [U] |
| npm global packages | `@google/gemini-cli` 0.65.0, `@kilocode/cli` 7.11.3, `@openhands/agent-canvas` 1.16.0, `@qwen-code/qwen-code` 0.31.1, `opencode-ai` 1.19.6 | [V] |
| Git | 2.55.0.windows.3 | [V] |
| .NET runtime | Microsoft.NETCore.App 9.0.19 and Microsoft.WindowsDesktop.App 9.0.19 | [V] |
| .NET SDK | None (`dotnet --list-sdks` empty; `dotnet --version` fails) | [U] |
| MSVC / Build Tools | Visual Studio 2022 Build Tools present; MSVC 14.44.35207; `link.exe` present at `...\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe` | [V] |
| Conda / mamba / micromamba / poetry / virtualenv / pyenv | Not found | [U] |
| Java / Go / PHP / Ruby | Not found | [U] |

The Rust host target is the MSVC triple, and the MSVC linker/Build Tools are present. No cross-compilation targets (for example wasm or Linux) are installed. Python 3.15 is the default interpreter, with 3.14.7 and 3.12 available through the `py` launcher; no `.venv` directory was found in the workspace.

### 3.4 Database software, services, and ports

| Item | Result | Status |
|---|---|---|
| Database-related services | None found for PostgreSQL, MySQL, MariaDB, Redis, MongoDB, Elasticsearch, InfluxDB, Docker, SQLite, DuckDB, or Neo4j | [V] |
| Listening port 5432 (PostgreSQL) | None | [V] |
| Listening port 3306/3307 (MySQL/MariaDB) | None | [V] |
| Listening port 6379 (Redis) | None | [V] |
| Listening port 7474/7687 (Neo4j) | None | [V] |
| Listening port 27017 (MongoDB) | None | [V] |
| Listening port 9200 (Elasticsearch) | None | [V] |
| Listening port 1433 (SQL Server) | None | [V] |
| Listening port 1521 (Oracle) | None | [V] |
| Listening port 11211 (Memcached) | None | [V] |
| Listening port 8000 | One Node.js process (PID 3844, started 2026-12-25 11:39:38), not a database service | [V] |
| Common install directories | No Docker, CUDA toolkit, PostgreSQL, Redis, MongoDB, or Neo4j directories found | [V] |
| Installed-program registry scan | No matches for PostgreSQL/Postgres/Redis/Neo4j/MongoDB/MySQL/MariaDB/Docker/DuckDB/SQLite/CUDA Toolkit | [V] |
| Docker executable / Desktop | Not found; `com.docker.service` not present | [V] |

Python database/ML library inventory:

| Package | Status |
|---|---|
| `numpy` | 1.26.4 installed |
| `redis` | 5.3.1 installed (client library; no server) |
| `SQLAlchemy` | 2.0.59 installed (SQL toolkit; no backend server confirmed) |
| `sqlite3` | Standard library; SQLite 3.53.4 |
| `duckdb` | Not installed |
| `psycopg2` / `psycopg` | Not installed |
| `pymongo` | Not installed |
| `neo4j` | Not installed |
| `pg8000` / `pymysql` | Not installed |
| `pandas` | Not installed |
| `torch` / `tensorflow` | Not installed |

---

## 4. Existing database installations

| Candidate | Installed server? | Installed client/library? | Evidence / notes |
|---|---|---|---|
| PostgreSQL | No | No | No service, port 5432, install directory, or registry match. |
| SQLite | No server (embedded engine only) | Yes, via Python stdlib 3.53.4 | No `sqlite3` CLI on PATH. Embedded use is available through Python. |
| DuckDB | No | No | No CLI, Python module, install directory, or registry match. |
| Neo4j | No | No | No service, ports 7474/7687, install directory, or registry match. |
| Redis | No | Client library only (`redis` 5.3.1) | No service, port 6379, install directory, or registry match. |
| MySQL / MariaDB | No | No | No service, ports 3306/3307, install directory, or registry match. |
| MongoDB | No | No | No service, port 27017, install directory, or registry match. |
| Microsoft SQL Server | No | No | No service or port 1433. |
| Oracle Database | No | No | No service or port 1521. |
| Memcached / other caches | No | No | No service or port 11211. |
| Docker / container databases | No | No | No Docker executable, Desktop path, or `com.docker.service`. |
| Other database engines | No evidence | — | No services or common ports found; a non-standard install outside checked locations cannot be fully ruled out. |

**Conclusion:** There are no persistent database services or server installations. SQLite is available only as an embedded Python library, and Redis/SQLAlchemy are client/library dependencies only. Any database work in the next research task will require either an embedded engine (SQLite or, if later installed, DuckDB), a native server installation, or a container/WSL-based stack — none of which is currently present.

---

## 5. Resource constraints

1. **C: free space is tight.** C: has about 23.81 GiB free (10.6%) out of 225.45 GiB. Rust target directories, Python caches, npm global packages, Windows updates, and database data files can consume this quickly. D: has 235.69 GiB free (94.6%) and is the better location for datasets, caches, and build outputs where permitted.
2. **GPU VRAM is modest.** The RTX 4050 has 6 GiB total, with about 4.74 GiB free after desktop/compositor usage at the snapshot. Large models, multiple contexts, or memory-heavy fine-tuning may not fit.
3. **GPU power is laptop-limited.** The GPU is capped at 50 W and was at 2 W / 50 W at idle P8. Sustained compute performance will be constrained by the laptop power/thermal envelope, not just VRAM.
4. **RAM headroom is moderate.** Total is 23.69 GiB; the performance counter reported about 12.09 GiB available and commit charge 15.30 GiB of a 25.19 GiB commit limit. Multiple database engines plus a browser/IDE/ML process stack could pressure memory.
5. **No Docker/WSL.** Containerized database stacks and WSL2 workflows are not available without installation/feature-enablement, which is outside this read-only task.
6. **No CUDA toolkit.** The driver exposes CUDA UMD 13.5, but `nvcc` is absent and no CUDA toolkit directory was found. Prebuilt ML wheels may still include CUDA runtime libraries, but native CUDA compilation is not available.
7. **No .NET SDK.** Only the .NET 9.0.19 runtime is installed; `dotnet build`/SDK workflows are unavailable.
8. **Sparse Python ML/data stack.** Only `numpy`, `redis`, and `SQLAlchemy` were found among the checked packages; `pandas`, `torch`, `tensorflow`, `duckdb`, and database drivers such as `psycopg2`/`pymongo`/`neo4j` are absent.
9. **Single disk / no redundancy.** The entire system is one 512 GB NVMe SSD with C: and D: partitions. There is no RAID or second physical disk; failure or filling of this disk affects all data.
10. **Unverified reliability/thermal telemetry.** SSD reliability counters were denied, and CPU/GPU sustained clocks, thermals, and power limits under load were not measured.

---

## 6. Development feasibility assessment

| Workload | Assessment | Rationale |
|---|---|---|
| Multiple database engines simultaneously | **Medium / conditional** | 24 GB RAM and 16 threads can support several lightweight engines (SQLite, Redis, small PostgreSQL instances), but not multiple heavy engines plus an IDE, browser, and ML workloads. C: free space makes database data/log placement on C: risky; D: is preferable. No servers are installed today. |
| Rust-based application development | **High** | Rust/Cargo 1.100.0, MSVC stable toolchain, MSVC Build Tools/linker, and 8C/16T are suitable. Only the host target is installed. C: free space is the main practical constraint for incremental builds; `CARGO_TARGET_DIR` on D: may help. |
| Python-based research and ML | **Medium** | Python 3.15/3.14/3.12, `uv`, and `numpy` are available, but `pandas`, `torch`, `tensorflow`, and most ML/data packages are absent. CPU research is feasible; GPU ML is limited by 6 GiB VRAM, about 4.74 GiB free, and a 50 W cap. Prefer 3.12/3.14 for ML wheel compatibility; 3.15 may lag some ML ecosystem support. |
| Local analytical workloads | **High for moderate data; limited for large in-memory data** | 8C/16T and NVMe storage are capable. 23.69 GiB RAM limits purely in-memory analytics; use D:, columnar formats, and external-memory engines. C: free space is tight. |
| Future GPU-assisted ML experiments | **Limited to small models / inference / quantized fine-tuning** | RTX 4050 6 GiB, compute 8.9, CUDA 13.5 driver, no toolkit, 50 W cap. Suitable for small models, inference, and quantization-aware experiments; not suitable for large-model training or multi-GPU work. Installing a CUDA/PyTorch stack would require a future approved task. |
| Running multiple heavy database engines simultaneously | **Low** | 24 GB RAM and a single 512 GB disk make concurrent heavy engines impractical alongside other workloads. Prefer one engine at a time or embedded engines. |

**Overall verdict:** The machine is a capable general-purpose development workstation for Rust and CPU-based research, with a usable but constrained GPU for small ML experiments. It is not suitable as a primary multi-engine database cluster or a large-scale GPU training host. The next research task should account for C: free space, 6 GiB VRAM/50 W limits, missing Docker/WSL, and the sparse Python package set.

---

## 7. Missing information

- CPU boost clocks, package power/thermal limits, fan behavior, and sustained performance under load. Only the WMI max-clock field was read.
- GPU sustained clocks, power/thermal behavior, and VRAM pressure under real load. Only an idle snapshot was captured.
- SSD reliability, temperature, wear, and error counters: `Get-StorageReliabilityCounter` returned access denied.
- Exact WSL/Hyper-V optional-feature states: DISM queries require elevation. Service/distribution checks indicate WSL is absent/unconfigured, but the feature-state values were not read.
- CUDA toolkit presence outside standard paths: `nvcc` is absent and the standard toolkit path is absent, but a non-standard installation was not exhaustively enumerated.
- Docker Desktop presence outside standard paths: common paths, PATH, and `com.docker.service` were checked; an unusual per-user or portable installation was not exhaustively ruled out.
- Whether any database engine is installed outside the checked install locations/registry paths: services and ports provide strong negative evidence, but a non-standard install cannot be fully excluded.
- RAM timings, validated profile, and `MemoryType` details: `MemoryType` reported 0/unknown; speed 4800 and module capacities were verified.
- The meaning of the registry `ProductName` “Windows 10” value versus the Windows 11 26H2 build/caption. The report treats build/version/caption as authoritative but flags the inconsistency.
- Whether D: is intended for datasets/build caches; no user intent was available.
- Project-level dependency manifests: the workspace contains only `Mark I phases.pdf` (301,518 bytes), with no `package.json`, `Cargo.toml`, `pyproject.toml`, or virtual environment found.
- Battery, thermal throttling, fan curves, and power-draw data were not measured (outside the requested scope).
- Network configuration, backup status, and RAID/redundancy were not assessed (single disk; outside the requested scope).

---

## 8. Recommendations for the next research task

1. **Treat this report as a timestamped baseline.** Re-run the same read-only commands after any future install/configuration change and diff the results.
2. **Use D: for research data, model caches, and build outputs where possible.** Keep C: headroom in mind; C: is at about 10.6% free. Avoid placing large datasets, databases, or cargo target directories on C: unless necessary.
3. **For database reconnaissance/prototyping, start with embedded engines.** SQLite is available immediately through Python. DuckDB would be a strong analytical choice if installed in a later approved task. PostgreSQL/Redis would require a native installation or a WSL/Docker stack; Docker/WSL are not currently present.
4. **For Rust, verify an actual build in a scratch location or with approval.** The toolchain and MSVC linker are present, but no project build was run (which would create target artifacts). If C: fills, plan a `CARGO_TARGET_DIR` on D:. Only the MSVC host target is installed; add targets only if a project requires them.
5. **For Python research/ML, prefer Python 3.12 or 3.14 for ML work** and use `uv` for isolated environments. Do not assume 3.15 wheel availability for every ML package. Install missing research/ML packages only in a later approved task.
6. **For GPU experiments, budget for 6 GiB VRAM and the 50 W laptop cap.** Start with small models, inference, and quantization/fine-tuning experiments; measure VRAM and power behavior before scaling. A CUDA toolkit/PyTorch installation is a separate future task; the current driver supports CUDA 13.5 but no `nvcc`/toolkit is present.
7. **For local analytics, use columnar/on-disk approaches and monitor RAM.** With 23.69 GiB total and roughly 12 GiB available at snapshot, large in-memory datasets should be chunked or offloaded to D:. DuckDB/Parquet patterns are likely more appropriate than loading everything into pandas.
8. **If WSL/Hyper-V feature states or SSD reliability counters are required, run elevated read-only queries in a future approved task.** Do not change features or settings as part of reconnaissance.
9. **Do not begin ADES implementation yet.** Use this baseline to define the next research task, explicit constraints, and any installation/change requests. No implementation work was started.

---

## Appendix A: Read-only methods and unavailable commands

Primary methods used: CIM/WMI queries (`Get-CimInstance`), Storage cmdlets (`Get-PhysicalDisk`, `Get-Disk`, `Get-Partition`, `Get-Volume`), PowerShell version tables, `rustup show`, `py --list`, `npm.cmd ls -g`, `nvidia-smi`, service/port enumeration, registry uninstall/FeatureUsage queries, and filesystem/path checks.

Unavailable, blocked, or incomplete commands/results:

| Command / item | Result |
|---|---|
| `wmic` | Not found; CIM cmdlets were used instead. |
| `pwsh` (PowerShell 7) | Not recognized; only Windows PowerShell 5.1 is present. |
| `docker` / Docker Desktop | Not found in PATH or standard paths; no `com.docker.service`. |
| `nvcc` | Not recognized; no CUDA toolkit. |
| `sqlite3` CLI | Not found; SQLite is available through Python’s standard library. |
| `duckdb` CLI / module | Not found / not installed. |
| `redis-server`, `mongod`, `postgres`, `psql`, `mysql` | Not recognized; no server/client installs found. |
| `Get-WindowsOptionalFeature -Online ...` | Requires elevation; feature states not read. |
| `Get-StorageReliabilityCounter` | Access denied (permission). |
| `wsl --status` | COM class not registered. |
| `wsl -l -v` | Did not complete within 120 s (hung). |
| `dotnet --version` | Fails because no .NET SDK is installed; runtime listing works. |
| `npm` (PowerShell) | Blocked by execution policy; `npm.cmd --version` works. |
| `nvidia-smi --query-gpu=...cuda_version` | Invalid query field; plain `nvidia-smi` and a valid query were used instead. |
| `rustc --print host` | Invalid print request; `rustup show` was used instead. |

No credentials, API keys, passwords, or private environment variables were read or included.
