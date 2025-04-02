<template>
  <div class="modal-overlay" @click.self="$emit('close')">
    <div class="modal-content">
      <h3>{{ $t('modals.addFiles.title') }}</h3>
      
      <div class="file-selector">
        <button @click="selectFiles">{{ $t('modals.addFiles.selectFiles') }}</button>
        <button @click="selectArchive">{{ $t('modals.addFiles.selectArchive') }}</button>
      </div>
      
      <div v-if="selectedFiles.length > 0" class="file-list">
        <h4>{{ $t('modals.addFiles.selectedFiles') }}</h4>
        <ul>
          <li v-for="file in selectedFiles" :key="file">
            {{ file }}
          </li>
        </ul>
      </div>
      
      <div class="modal-actions">
        <button @click="$emit('close')">{{ $t('common.cancel') }}</button>
        <button 
          @click="addFiles" 
          :disabled="selectedFiles.length === 0"
        >
          {{ $t('common.add') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent, ref } from 'vue';
import * as dialog from  '@tauri-apps/plugin-dialog';
import * as fs  from '@tauri-apps/plugin-fs';

export default defineComponent({
  name: 'AddFilesModal',
  emits: ['close', 'add-files'],
  setup(props, { emit }) {
    const selectedFiles = ref<string[]>([]);

    const selectFiles = async () => {
      try {
        const result = await dialog.open({
          multiple: true,
          filters: [{
            name: 'BMS Files',
            extensions: ['bms', 'bme', 'bml', 'pms', 'bmson']
          }]
        });
        
        if (result) {
          const files = Array.isArray(result) ? result : [result];
          selectedFiles.value = [...selectedFiles.value, ...files];
        }
      } catch (error) {
        console.error('Error selecting files:', error);
      }
    };

    const selectArchive = async () => {
      try {
        const result = await dialog.open({
          multiple: false,
          filters: [{
            name: 'Archives',
            extensions: ['zip', '7z', 'rar']
          }]
        });
        
        if (result) {
          selectedFiles.value = [...selectedFiles.value, result as string];
        }
      } catch (error) {
        console.error('Error selecting archive:', error);
      }
    };

    const addFiles = () => {
      emit('add-files', selectedFiles.value);
      emit('close');
    };

    return {
      selectedFiles,
      selectFiles,
      selectArchive,
      addFiles
    };
  }
});
</script>

<style scoped>
.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background-color: rgba(0, 0, 0, 0.5);
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 1000;
}

.modal-content {
  background-color: white;
  padding: 20px;
  border-radius: 5px;
  max-width: 600px;
  width: 80%;
  max-height: 80vh;
  overflow-y: auto;
}

.dark-mode .modal-content {
  background-color: #2d2d2d;
}

h3 {
  margin-top: 0;
}

.file-selector {
  margin: 15px 0;
  display: flex;
  gap: 10px;
}

.file-list {
  margin: 15px 0;
  max-height: 200px;
  overflow-y: auto;
}

.file-list ul {
  list-style: none;
  padding: 0;
  margin: 0;
}

.file-list li {
  padding: 5px;
  border-bottom: 1px solid #eee;
}

.dark-mode .file-list li {
  border-bottom-color: #444;
}

.modal-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 15px;
}

button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>
