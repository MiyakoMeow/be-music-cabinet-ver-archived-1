<template>
  <div class="folder-list">
    <h3>{{ $t('headers.folders') }}</h3>
    <ul>
      <li 
        v-for="folder in folders" 
        :key="folder.path"
        :class="{ active: selectedFolder === folder.path }"
        @click="$emit('select-folder', folder.path)"
      >
        {{ folder.path }}
      </li>
    </ul>
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType } from 'vue';

interface Folder {
  path: string;
}

export default defineComponent({
  name: 'FolderList',
  props: {
    folders: {
      type: Array as PropType<Folder[]>,
      required: true
    },
    selectedFolder: {
      type: String,
      default: null
    }
  },
  emits: ['select-folder']
});
</script>

<style scoped>
.folder-list {
  flex: 2;
  overflow-y: auto;
  padding: 8px;
  border-right: 1px solid #ddd;
}

.dark-mode .folder-list {
  border-right-color: #444;
}

h3 {
  margin-top: 0;
}

ul {
  list-style: none;
  padding: 0;
  margin: 0;
}

li {
  padding: 4px 8px;
  cursor: pointer;
}

li:hover {
  background-color: #f0f0f0;
}

.dark-mode li:hover {
  background-color: #333;
}

li.active {
  background-color: #e0e0e0;
  font-weight: bold;
}

.dark-mode li.active {
  background-color: #444;
}
</style>

