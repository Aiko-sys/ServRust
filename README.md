# ServRust

ServRust is a lightweight service core written in Rust for Linux systems.

This project was created as an experimental system service to explore concepts of systems programming using Rust, including process interaction, system monitoring and modular service architecture.

The goal of the project is to demonstrate how Rust can be used to build reliable and efficient system-level services.

---

## Features

* System metrics monitoring (CPU, memory, disk)
* Execution of system commands
* Communication through UNIX sockets
* Modular service structure
* Lightweight and efficient runtime

---

## Architecture

```
Client Applications
        │
        │ UNIX Socket
        ▼
     ServRust
  ┌───────────────┐
  │ Metrics       │
  │ Command Exec  │
  │ Service Mgmt  │
  └───────────────┘
        │
        ▼
   Linux System
```

ServRust acts as a local system service that interacts with the host operating system and exposes functionality to other applications through internal communication mechanisms.

---

## Technologies

* Rust
* Linux
* UNIX Sockets
* System Commands

---

## Project Purpose

This repository is intended as a technical showcase for:

* Rust systems programming
* Linux service design
* modular backend architecture

The code focuses on clarity and experimentation rather than production deployment.

---

## Running

Clone the repository:

```bash
git clone https://github.com/your-username/servrust.git
cd servrust
```

Run the project:

```bash
cargo run
```

---

## License

This project is available under the MIT License.
