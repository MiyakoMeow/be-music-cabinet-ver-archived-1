<template>
  <div :class="['app-container', { 'dark-mode': darkMode }]">
    <div class="menu-bar">
      <button @click="addFiles">{{ $t('menu.addFiles') }}</button>
      <button @click="showUnclassified">{{ $t('menu.unclassified') }}</button>
      <button @click="toggleDarkMode">{{ $t('menu.toggleDarkMode') }}</button>
      <select v-model="currentLanguage" @change="changeLanguage">
        <option value="en">English</option>
        <option value="ja">日本語</option>
        <option value="zh">中文</option>
      </select>
    </div>
    
    <div class="main-content">
      <FolderList 
        :folders="folders" 
        @select-folder="selectFolder"
      />
      
      <WorkList 
        v-if="selectedFolder"
        :works="works" 
        @select-work="selectWork"
      />
      
      <BmsFileList 
        v-if="selectedWork"
        :files="bmsFiles"
      />
    </div>
    
    <div class="status-bar">
      {{ statusMessage }}
    </div>
    
    <!-- Modals -->
    <AddFilesModal 
      v-if="showAddFilesModal"
      @close="showAddFilesModal = false"
      @add-files="handleAddFiles"
    />
    
    <UnclassifiedModal 
      v-if="showUnclassifiedModal"
      @close="showUnclassifiedModal = false"
    />
  </div>
</template>

<script lang="ts">
import { defineComponent, ref, onMounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import FolderList from './components/FolderList.vue';
import WorkList from './components/WorkList.vue';
import BmsFileList from './components/BmsFileList.vue';
import AddFilesModal from './components/AddFilesModal.vue';
import UnclassifiedModal from './components/UnclassifiedModal.vue';

interface Folder {
  path: string;
}

interface Work {
  path: string;
  title: string;
  artist: string;
}

interface BmsFile {
  path: string;
  sha256: string;
  title: string;
  subtitle: string;
  artist: string;
  subartist: string;
  genre: string;
}

export default defineComponent({
  name: 'App',
  components: {
    FolderList,
    WorkList,
    BmsFileList,
    AddFilesModal,
    UnclassifiedModal
  },
  setup() {
    const { t, locale } = useI18n();
    
    const folders = ref<Folder[]>([]);
    const works = ref<Work[]>([]);
    const bmsFiles = ref<BmsFile[]>([]);
    const selectedFolder = ref<string | null>(null);
    const selectedWork = ref<string | null>(null);
    const statusMessage = ref<string>('');
    const darkMode = ref<boolean>(false);
    const showAddFilesModal = ref<boolean>(false);
    const showUnclassifiedModal = ref<boolean>(false);
    const currentLanguage = ref<string>('en');
    
    const loadFolders = async () => {
      try {
        folders.value = await invoke('get_folders');
      } catch (error) {
        statusMessage.value = t('errors.loadFoldersFailed');
        console.error(error);
      }
    };
    
    const selectFolder = async (folderPath: string) => {
      selectedFolder.value = folderPath;
      selectedWork.value = null;
      bmsFiles.value = [];
      
      try {
        works.value = await invoke('get_works_in_folder', { folderPath });
      } catch (error) {
        statusMessage.value = t('errors.loadWorksFailed');
        console.error(error);
      }
    };
    
    const selectWork = async (workPath: string) => {
      selectedWork.value = workPath;
      
      try {
        bmsFiles.value = await invoke('get_bms_files_in_work', { workPath });
      } catch (error) {
        statusMessage.value = t('errors.loadBmsFilesFailed');
        console.error(error);
      }
    };
    
    const addFiles = () => {
      showAddFilesModal.value = true;
    };
    
    const showUnclassified = () => {
      showUnclassifiedModal.value = true;
    };
    
    const handleAddFiles = async (files: string[]) => {
      try {
        await invoke('add_differential_files', { paths: files });
        statusMessage.value = t('messages.filesAdded');
        
        // Refresh data
        if (selectedFolder.value) {
          await selectFolder(selectedFolder.value);
        }
      } catch (error) {
        statusMessage.value = t('errors.addFilesFailed');
        console.error(error);
      }
    };
    
    const toggleDarkMode = () => {
      darkMode.value = !darkMode.value;
    };
    
    const changeLanguage = () => {
      locale.value = currentLanguage.value;
    };
    
    onMounted(() => {
      loadFolders();
    });
    
    return {
      folders,
      works,
      bmsFiles,
      selectedFolder,
      selectedWork,
      statusMessage,
      darkMode,
      showAddFilesModal,
      showUnclassifiedModal,
      currentLanguage,
      selectFolder,
      selectWork,
      addFiles,
      showUnclassified,
      handleAddFiles,
      toggleDarkMode,
      changeLanguage
    };
  }
});
</script>

<style>
.app-container {
  display: flex;
  flex-direction: column;
  height: 100vh;
  background-color: #ffffff;
  color: #333333;
}

.app-container.dark-mode {
  background-color: #1a1a1a;
  color: #f0f0f0;
}

.menu-bar {
  padding: 8px;
  background-color: #f0f0f0;
  border-bottom: 1px solid #ddd;
}

.menu-bar.dark-mode {
  background-color: #2d2d2d;
  border-bottom-color: #444;
}

.main-content {
  display: flex;
  flex: 1;
  overflow: hidden;
}

.status-bar {
  padding: 4px 8px;
  background-color: #f0f0f0;
  border-top: 1px solid #ddd;
  font-size: 0.9em;
}

.status-bar.dark-mode {
  background-color: #2d2d2d;
  border-top-color: #444;
}

button {
  margin-right: 8px;
  padding: 4px 8px;
}
</style>
