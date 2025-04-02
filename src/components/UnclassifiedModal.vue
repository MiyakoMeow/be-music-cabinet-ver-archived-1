<template>
  <div class="modal-overlay" @click.self="$emit('close')">
    <div class="modal-content">
      <h3>{{ $t('modals.unclassified.title') }}</h3>
      
      <div v-if="files.length > 0" class="file-list">
        <table>
          <thead>
            <tr>
              <th>{{ $t('headers.title') }}</th>
              <th>{{ $t('headers.artist') }}</th>
              <th>{{ $t('headers.actions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="file in files" :key="file.path">
              <td>{{ file.title }}</td>
              <td>{{ file.artist }}</td>
              <td>
                <button @click="classifyFile(file)">{{ $t('common.classify') }}</button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      
      <div v-else class="empty-message">
        {{ $t('modals.unclassified.noFiles') }}
      </div>
      
      <div class="modal-actions">
        <button @click="$emit('close')">{{ $t('common.close') }}</button>
      </div>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent, ref, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/tauri';

interface UnclassifiedFile {
  path: string;
  title: string;
  artist: string;
}

export default defineComponent({
  name: 'UnclassifiedModal',
  emits: ['close'],
  setup() {
    const files = ref<UnclassifiedFile[]>([]);

    const loadUnclassifiedFiles = async () => {
      try {
        // TODO: Implement actual unclassified files loading
        files.value = [
          { path: '/path/to/file1.bms', title: 'Unclassified Song 1', artist: 'Unknown Artist' },
          { path: '/path/to/file2.bms', title: 'Unclassified Song 2', artist: 'Unknown Artist' }
        ];
      } catch (error) {
        console.error('Error loading unclassified files:', error);
      }
    };

    const classifyFile = async (file: UnclassifiedFile) => {
      // TODO: Implement classification logic
      console.log('Classifying file:', file);
    };

    onMounted(() => {
      loadUnclassifiedFiles();
    });

    return {
      files,
      classifyFile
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
  max-width: 800px;
  width: 90%;
  max-height: 80vh;
  overflow-y: auto;
}

.dark-mode .modal-content {
  background-color: #2d2d2d;
}

h3 {
  margin-top: 0;
}

.file-list {
  margin: 15px 0;
  max-height: 60vh;
  overflow-y: auto;
}

table {
  width: 100%;
  border-collapse: collapse;
}

th, td {
  padding: 8px;
  text-align: left;
  border-bottom: 1px solid #ddd;
}

.dark-mode th,
.dark-mode td {
  border-bottom-color: #444;
}

th {
  font-weight: bold;
}

.empty-message {
  padding: 20px;
  text-align: center;
  color: #666;
}

.dark-mode .empty-message {
  color: #aaa;
}

.modal-actions {
  display: flex;
  justify-content: flex-end;
  margin-top: 15px;
}
</style>

