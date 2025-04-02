<template>
  <div class="bms-file-list">
    <h3>{{ $t('headers.bmsFiles') }}</h3>
    <table>
      <thead>
        <tr>
          <th @click="sortBy('title')">
            {{ $t('headers.title') }}
            <span v-if="sortColumn === 'title'">{{ sortDirection === 'asc' ? '↑' : '↓' }}</span>
          </th>
          <th @click="sortBy('subtitle')">
            {{ $t('headers.subtitle') }}
            <span v-if="sortColumn === 'subtitle'">{{ sortDirection === 'asc' ? '↑' : '↓' }}</span>
          </th>
          <th @click="sortBy('artist')">
            {{ $t('headers.artist') }}
            <span v-if="sortColumn === 'artist'">{{ sortDirection === 'asc' ? '↑' : '↓' }}</span>
          </th>
          <th @click="sortBy('subartist')">
            {{ $t('headers.subartist') }}
            <span v-if="sortColumn === 'subartist'">{{ sortDirection === 'asc' ? '↑' : '↓' }}</span>
          </th>
          <th @click="sortBy('genre')">
            {{ $t('headers.genre') }}
            <span v-if="sortColumn === 'genre'">{{ sortDirection === 'asc' ? '↑' : '↓' }}</span>
          </th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="file in sortedFiles" :key="file.path">
          <td>{{ file.title }}</td>
          <td>{{ file.subtitle }}</td>
          <td>{{ file.artist }}</td>
          <td>{{ file.subartist }}</td>
          <td>{{ file.genre }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType, computed, ref } from 'vue';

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
  name: 'BmsFileList',
  props: {
    files: {
      type: Array as PropType<BmsFile[]>,
      required: true
    }
  },
  setup(props) {
    const sortColumn = ref<string>('title');
    const sortDirection = ref<'asc' | 'desc'>('asc');

    const sortedFiles = computed(() => {
      return [...props.files].sort((a, b) => {
        const aValue = a[sortColumn.value as keyof BmsFile] || '';
        const bValue = b[sortColumn.value as keyof BmsFile] || '';
        
        if (aValue < bValue) {
          return sortDirection.value === 'asc' ? -1 : 1;
        }
        if (aValue > bValue) {
          return sortDirection.value === 'asc' ? 1 : -1;
        }
        return 0;
      });
    });

    const sortBy = (column: string) => {
      if (sortColumn.value === column) {
        sortDirection.value = sortDirection.value === 'asc' ? 'desc' : 'asc';
      } else {
        sortColumn.value = column;
        sortDirection.value = 'asc';
      }
    };

    return {
      sortColumn,
      sortDirection,
      sortedFiles,
      sortBy
    };
  }
});
</script>

<style scoped>
.bms-file-list {
  flex: 3;
  overflow-y: auto;
  padding: 8px;
}

h3 {
  margin-top: 0;
}

table {
  width: 100%;
  border-collapse: collapse;
}

th, td {
  padding: 4px 8px;
  text-align: left;
  border-bottom: 1px solid #ddd;
}

.dark-mode th,
.dark-mode td {
  border-bottom-color: #444;
}

th {
  font-weight: bold;
  cursor: pointer;
  user-select: none;
}

th:hover {
  background-color: #f0f0f0;
}

.dark-mode th:hover {
  background-color: #333;
}

tbody tr:hover {
  background-color: #f0f0f0;
}

.dark-mode tbody tr:hover {
  background-color: #333;
}
</style>

