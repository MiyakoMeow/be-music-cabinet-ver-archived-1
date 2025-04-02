import { createI18n } from 'vue-i18n';

const messages = {
  en: {
    menu: {
      addFiles: 'Add Files',
      unclassified: 'Unclassified Files',
      toggleDarkMode: 'Toggle Dark Mode'
    },
    headers: {
      folders: 'Folders',
      works: 'Works',
      bmsFiles: 'BMS Files',
      title: 'Title',
      subtitle: 'Subtitle',
      artist: 'Artist',
      subartist: 'Sub Artist',
      genre: 'Genre',
      actions: 'Actions'
    },
    modals: {
      addFiles: {
        title: 'Add BMS Files',
        selectFiles: 'Select BMS Files',
        selectArchive: 'Select Archive',
        selectedFiles: 'Selected Files'
      },
      unclassified: {
        title: 'Unclassified Files',
        noFiles: 'No unclassified files found'
      }
    },
    common: {
      cancel: 'Cancel',
      add: 'Add',
      close: 'Close',
      classify: 'Classify'
    },
    messages: {
      filesAdded: 'Files added successfully'
    },
    errors: {
      loadFoldersFailed: 'Failed to load folders',
      loadWorksFailed: 'Failed to load works',
      loadBmsFilesFailed: 'Failed to load BMS files',
      addFilesFailed: 'Failed to add files'
    }
  },
  ja: {
    // Japanese translations...
  },
  zh: {
    // Chinese translations...
  }
};

const i18n = createI18n({
  legacy: false,
  locale: 'en',
  fallbackLocale: 'en',
  messages
});

export default i18n;

