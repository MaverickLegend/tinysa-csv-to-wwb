<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

const csvData = ref<string[][] | null>(null);
const errorMsg = ref("");
const successMsg = ref("");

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
    successMsg.value = `Archivo cargado: ${data.length} filas`;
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


    <div v-if="successMsg" style="color: green; margin-top: 1rem;">
      ✓ {{ successMsg }}
    </div>

    <div v-if="errorMsg" style="color: red; margin-top: 1rem;">
      ✗ {{ errorMsg }}
    </div>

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
  margin-top: 1rem;
  gap: 1rem;
}

a {
  font-weight: 500;
  color: #646cff;
  text-decoration: inherit;
}

a:hover {
  color: #535bf2;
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


@media (prefers-color-scheme: dark) {
  :root {
    color: #f6f6f6;
    background-color: #2f2f2f;
  }

  a:hover {
    color: #24c8db;
  }

  input,
  button {
    color: #ffffff;
    background-color: #0f0f0f98;
  }

  button:active {
    background-color: #0f0f0f69;
  }
}
</style>