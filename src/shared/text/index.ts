import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import en from './en.json';

const RIGHT_TO_LEFT = /\p{Script=Arabic}|\p{Script=Hebrew}/u;

/**
 * An Arabic name in an English sentence would pull the signs around it to its other side.
 * These two characters do not show, and keep it apart.
 */
function keepTogether(value: string) {
  return RIGHT_TO_LEFT.test(value) ? `\u2068${value}\u2069` : value;
}

/**
 * Every word the viewer reads comes from a file in this folder, one file per
 * language. English is the only language in version 1.
 */
i18n.use(initReactI18next).init({
  lng: 'en',
  fallbackLng: 'en',
  resources: { en: { translation: en } },
  // React already makes text safe to show, so this has only the names to care for.
  interpolation: { escape: keepTogether },
});

export { useTranslation as useText } from 'react-i18next';
