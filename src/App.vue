<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

const csvData = ref<string[][] | null>(null);
const errorMsg = ref("");
const successMsg = ref("");
const loadedFileName = ref("");

const readCSV = async () => {
  try {
    errorMsg.value = "";
    successMsg.value = "";

    // Abrir selector de archivos
    const filePath = await open({
      multiple: false,
      filters: [{
        name: 'CSV',
        extensions: ['csv']
      }]
    });

    if (!filePath) {
      return; // Usuario canceló
    }

    // Invocar comando de Rust para leer el CSV
    const data = await invoke<string[][]>("read_csv_file", {
      filePath: filePath
    });

    csvData.value = data;
    loadedFileName.value = filePath.split(/[\\/]/).pop() || "archivo.csv";
    successMsg.value = "";
    console.log("CSV leído:", data);
  } catch (error) {
    errorMsg.value = `Error al leer el archivo: ${error}`;
    console.error(error);
  }
}

const processAndExport = async () => {
  if (!csvData.value) {
    errorMsg.value = "No hay datos para procesar";
    return;
  }

  try {
    errorMsg.value = "";
    successMsg.value = "";

    // Aquí puedes procesar/transformar los datos si es necesario
    // Por ahora solo los exportamos tal cual
    const processedData = csvData.value;

    // Abrir diálogo "Guardar como"
    const savePath = await save({
      filters: [{
        name: 'CSV',
        extensions: ['csv']
      }],
      defaultPath: 'output.csv'
    });

    if (!savePath) {
      return; // Usuario canceló
    }

    // Escribir el archivo
    await invoke("write_csv_file", {
      filePath: savePath,
      data: processedData
    });

    successMsg.value = `Archivo exportado exitosamente a: ${savePath}`;
  } catch (error) {
    errorMsg.value = `Error al exportar el archivo: ${error}`;
    console.error(error);
  }
}

</script>

<template>
  <main class="container">
    <h2>Conversor CSV TinySA a WWB</h2>
    <div class="btn-container">
      <button class="btn" @click="readCSV">
        📂 Cargar archivo CSV
      </button>
      <button class="btn" v-if="csvData" @click="processAndExport">
        ⚙️ Procesar y Exportar
      </button>
    </div>

    <div v-if="csvData" class="file-loaded">
      <div class="file-info">
        📄 <strong>{{ loadedFileName }}</strong>
      </div>
      <div class="file-stats">
        {{ csvData.length }} filas cargadas
      </div>
    </div>

    <div v-if="successMsg" class="success-msg">
      <span class="success-icon">✓</span>
      <span>{{ successMsg }}</span>
    </div>

    <div v-if="errorMsg" class="error-msg">
      <span class="error-icon">✗</span>
      <span>{{ errorMsg }}</span>
    </div>

    <div class="version">v0.1.0 by MaverickLegend</div>
  </main>
</template>

<style>
:root {
  font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 24px;
  font-weight: 400;

  color: #0f0f0f;
  background-color: #f6f6f6;

  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  -webkit-text-size-adjust: 100%;
}

.container {
  margin: 0;
  padding-top: 10vh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  text-align: center;
}

.btn-container {
  display: flex;
  flex-direction: column;
  justify-content: center;
  padding: 2rem 5rem;
  margin-top: 1rem;
  gap: 1rem;
}

h1 {
  text-align: center;
}

.btn {
  border-radius: 8px;
  border: 1px solid transparent;
  font-weight: 500;
  font-family: inherit;
  color: #0f0f0f;
  background-color: #ffffff;
  transition: border-color 0.25s;
  box-shadow: 0 2px 2px rgba(0, 0, 0, 0.2);
  padding: 0.6rem 1.2rem;
  font-size: 1rem;
  cursor: pointer;
  outline: none;
}

.btn:hover {
  border-color: #396cd8;
}

.btn:active {
  border-color: #396cd8;
  background-color: #e8e8e8;
}

.file-loaded {
  margin-top: 1.5rem;
  padding: 1rem;
  background-color: #e3f2fd;
  border-left: 4px solid #2196f3;
  border-radius: 4px;
  max-width: 400px;
  margin-left: auto;
  margin-right: auto;
}

.file-info {
  font-size: 1rem;
  margin-bottom: 0.5rem;
  color: #1565c0;
}

.file-stats {
  font-size: 0.9rem;
  color: #1976d2;
  opacity: 0.8;
}

.success-msg {
  margin-top: 1.5rem;
  padding: 1rem;
  background-color: #e8f5e9;
  border-left: 4px solid #4caf50;
  border-radius: 4px;
  max-width: 500px;
  margin-left: auto;
  margin-right: auto;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: #2e7d32;
}

.success-icon {
  font-size: 1.2rem;
  font-weight: bold;
}

.error-msg {
  margin-top: 1.5rem;
  padding: 1rem;
  background-color: #ffebee;
  border-left: 4px solid #f44336;
  border-radius: 4px;
  max-width: 500px;
  margin-left: auto;
  margin-right: auto;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: #c62828;
}

.error-icon {
  font-size: 1.2rem;
  font-weight: bold;
}

.version {
  position: fixed;
  bottom: 1rem;
  right: 1rem;
  font-size: 0.85rem;
  color: #999;
  font-weight: 500;
}

@media (prefers-color-scheme: dark) {
  :root {
    color: #f6f6f6;
    background-color: #2f2f2f;
  }

  .btn {
    color: #ffffff;
    background-color: #0f0f0f98;
  }

  .btn:active {
    background-color: #0f0f0f69;
  }

  .file-loaded {
    background-color: #1a237e;
    border-left-color: #3f51b5;
  }

  .file-info {
    color: #90caf9;
  }

  .file-stats {
    color: #64b5f6;
  }

  .success-msg {
    background-color: #1b5e20;
    border-left-color: #4caf50;
    color: #a5d6a7;
  }

  .error-msg {
    background-color: #b71c1c;
    border-left-color: #f44336;
    color: #ef9a9a;
  }

  .version {
    color: #666;
  }
}
</style>