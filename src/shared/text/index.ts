import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import en from './en.json';

/**
 * Every word the viewer reads comes from a file in this folder, one file per
 * language. English is the only language in version 1.
 */
i18n.use(initReactI18next).init({
  lng: 'en',
  fallbackLng: 'en',
  resources: { en: { translation: en } },
  // React already makes text safe to show.
  interpolation: { escapeValue: false },
});

export { useTranslation as useText } from 'react-i18next';
