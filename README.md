# TinySA to WWB Converter

![Version](https://img.shields.io/badge/version-0.1.0-blue.svg)
![License](https://img.shields.io/badge/license-MIT-green.svg)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-lightgrey.svg)

**Herramienta gratuita para profesionales del audio en vivo**

Aplicación de escritorio que convierte archivos CSV exportados desde **TinySA** (analizador de espectro portátil) al formato compatible con **SHURE Wireless Workbench (WWB)**, estándar en la industria del audio profesional.

Esta solución surge de la necesidad en el rubro del sonido en vivo de integrar mediciones de TinySA directamente en WWB, algo que no es posible de forma nativa.

## Características

- ✅ **100% Gratuito y Open Source**
- ✅ Conversión automática de frecuencias (Hz → MHz)
- ✅ Interfaz simple e intuitiva
- ✅ Sin instalación requerida (ejecutable portable)
- ✅ Compatible con Windows 10 y 11
- ✅ Soporte automático de WebView2

---

## Descarga e Instalación

### Para Usuarios (Profesionales del Audio)

1. **Descarga** el archivo `tinysa-csv-to-wwb.exe` desde [Releases](../../releases)
2. **Ejecuta** el archivo descargado

#### Advertencia de Windows SmartScreen

Es normal que Windows muestre una advertencia de seguridad en aplicaciones sin firma digital costosa:

1. Aparecerá: _"Windows protegió tu PC"_
2. Haz clic en **"Más información"**
3. Luego en **"Ejecutar de todos modos"**

Esto es completamente seguro - la aplicación es código abierto y puedes verificar el código fuente aquí.

---

## Cómo Usar

1. **Exporta tu escaneo desde TinySA** en formato CSV
2. **Abre la aplicación** TinySA to WWB Converter
3. **Clic en "📂 Cargar archivo CSV"** y selecciona tu archivo de TinySA
4. **Clic en "⚙️ Procesar y Exportar"**
5. **Guarda** el archivo convertido
6. **Importa** el archivo resultante en SHURE Wireless Workbench

### Formato de Entrada (TinySA)

```csv
300000000,000;-103,077
300400400,000;-103,077
300800801,000;-101,925
```

### Formato de Salida (WWB)

```csv
300.4004,-103.077
300.8008,-101.925
301.2012,-101.35
```

---

## Requisitos del Sistema

- **Sistema Operativo:** Windows 10 (versión 1809+) o Windows 11
- **WebView2:** Se instala automáticamente si es necesario
- **Espacio en disco:** ~10 MB
- **Permisos:** No requiere administrador (excepto si falta WebView2)

---

## Solución de Problemas

### La aplicación no inicia

- **Windows 11:** WebView2 ya viene incluido
- **Windows 10:** La app instalará WebView2 automáticamente (requiere internet la primera vez)
- Si persiste, descarga WebView2 manualmente: https://go.microsoft.com/fwlink/p/?LinkId=2124703

### El archivo no se importa en WWB

- Verifica que el archivo exportado tenga extensión `.csv`
- Asegúrate de que WWB esté configurado para aceptar archivos CSV con delimitador de coma

### Error al leer el archivo CSV de TinySA

- Verifica que el archivo esté en formato CSV con separador `;` (punto y coma)
- El archivo debe tener dos columnas: frecuencia y amplitud

---

## Para Desarrolladores

### Tecnologías Utilizadas

- **Frontend:** Vue 3 + TypeScript + Vite
- **Backend:** Rust + Tauri v2
- **UI:** CSS personalizado con soporte para modo oscuro

### Instalación del Entorno de Desarrollo

#### Requisitos Previos

- [Node.js](https://nodejs.org/) v18+
- [pnpm](https://pnpm.io/) v8+
- [Rust](https://www.rust-lang.org/tools/install) (con cargo)
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/prerequisites/)

#### Instalación

```bash
# Clonar el repositorio
git clone https://github.com/tu-usuario/tinysa-csv-to-wwb.git
cd tinysa-csv-to-wwb

# Instalar dependencias
pnpm install

# Modo desarrollo
pnpm tauri dev

# Generar ejecutable
pnpm tauri build
```

### Estructura del Proyecto

```
tinysa-csv-to-wwb/
├── src/                    # Frontend Vue
│   ├── App.vue            # Componente principal
│   └── main.ts
├── src-tauri/             # Backend Rust
│   ├── src/
│   │   └── lib.rs         # Lógica de conversión CSV
│   └── tauri.conf.json    # Configuración de Tauri
└── README.md
```

### Comandos Disponibles

```bash
pnpm dev          # Ejecutar en modo desarrollo
pnpm build        # Compilar frontend
pnpm tauri dev    # Ejecutar app completa en dev
pnpm tauri build  # Generar ejecutable de producción
```

---

## Contribuciones

Las contribuciones son bienvenidas. Si encuentras un bug o tienes una sugerencia:

1. Abre un [Issue](../../issues)
2. Describe el problema o mejora
3. Si deseas contribuir código, abre un Pull Request

---

## Licencia

Este proyecto es **software libre** distribuido bajo la licencia MIT.

```
MIT License - Copyright (c) 2026 MaverickLegend

Se permite el uso, copia, modificación y distribución gratuita.
```

---

## Contacto y Soporte

- **Issues:** [GitHub Issues](../../issues)
- **Desarrollador:** MaverickLegend
- **Comunidad:** Profesionales del audio en vivo

---

## Agradecimientos

Herramienta creada por y para la comunidad de técnicos de sonido en vivo. Si te resulta útil, no olvides darle una estrella ⭐ al proyecto.

---
