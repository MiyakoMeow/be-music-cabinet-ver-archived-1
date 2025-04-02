<template>
  <div class="work-list">
    <h3>{{ $t('headers.works') }}</h3>
    <table>
      <thead>
        <tr>
          <th>{{ $t('headers.title') }}</th>
          <th>{{ $t('headers.artist') }}</th>
        </tr>
      </thead>
      <tbody>
        <tr 
          v-for="work in works" 
          :key="work.path"
          :class="{ active: selectedWork === work.path }"
          @click="$emit('select-work', work.path)"
        >
          <td>{{ work.title }}</td>
          <td>{{ work.artist }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType } from 'vue';

interface Work {
  path: string;
  title: string;
  artist: string;
}

export default defineComponent({
  name: 'WorkList',
  props: {
    works: {
      type: Array as PropType<Work[]>,
      required: true
    },
    selectedWork: {
      type: String,
      default: null
    }
  },
  emits: ['select-work']
});
</script>

<style scoped>
.work-list {
  flex: 2.5;
  overflow-y: auto;
  padding: 8px;
  border-right: 1px solid #ddd;
}

.dark-mode .work-list {
  border-right-color: #444;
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
}

tbody tr {
  cursor: pointer;
}

tbody tr:hover {
  background-color: #f0f0f0;
}

.dark-mode tbody tr:hover {
  background-color: #333;
}

tr.active {
  background-color: #e0e0e0;
  font-weight: bold;
}

.dark-mode tr.active {
  background-color: #444;
}
</style>

