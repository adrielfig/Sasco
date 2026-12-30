// Every text that people see: the ones of the client for Windows (client/texts) and, over them,
// the ones that are different in the app (android/texts).

const CODES = ['en', 'de', 'es', 'fr', 'pt-BR', 'zh-CN', 'ja', 'ko'];

async function loadTexts(code) {
  const texts = {};
  for (const folder of ['client-texts', 'texts']) {
    const file = await (await fetch(`${folder}/${code}.txt`)).text();
    for (const line of file.split(/\r?\n/)) {
      const [key, text] = line.split(' = ');
      if (text) texts[key] = text;
    }
  }
  return texts;
}

const loaded = await Promise.all(CODES.map(loadTexts));
export const languages = Object.fromEntries(CODES.map((code, index) => [code, loaded[index]]));

function findLanguage() {
  const wanted = [localStorage.getItem('language') ?? '', ...navigator.languages];
  const sameLanguage = (code) => Object.keys(languages).find((known) => known.slice(0, 2) === code.slice(0, 2));
  return wanted.map(sameLanguage).find(Boolean) ?? 'en';
}

export let language = findLanguage();

export function t(key, values = {}) {
  const text = languages[language][key] ?? key; // the server may send an error of the system, which has no translation
  return text.replace(/\{(\w+)\}/g, (_, name) => values[name]);
}

/** Fills the elements of the page that name a text. */
export function showTexts() {
  document.documentElement.lang = language;
  for (const element of document.querySelectorAll('[data-text]')) element.textContent = t(element.dataset.text);
  for (const element of document.querySelectorAll('[data-label]')) element.ariaLabel = t(element.dataset.label);
  for (const element of document.querySelectorAll('[data-placeholder]')) element.placeholder = t(element.dataset.placeholder);
}

export function setLanguage(code) {
  language = code;
  localStorage.setItem('language', code);
  showTexts();
}
