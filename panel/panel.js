import { language, languages, setLanguage, showTexts, t } from './i18n.js';

const $ = (id) => document.getElementById(id);
let status;

for (const [code, { languageName }] of Object.entries(languages)) {
  $('language').append(new Option(languageName, code, false, code === language));
}
$('language').onchange = () => {
  setLanguage($('language').value);
  update('/status');
};
showTexts();

// Every path answers with the state of the server, after doing what it says.
async function update(path) {
  const answer = await fetch(path).then((response) => response.json());
  status = answer.status;
  const { power, link, problems } = status;
  $('state').textContent = t(`server_${power}`);
  $('power').textContent = t(power === 'off' ? 'turn_on' : 'turn_off');
  $('power').classList.toggle('primary', power === 'off');
  $('link-box').hidden = power !== 'on';
  $('link').textContent = link;
  $('set-up-link').hidden = !problems.includes('no_fixed_link');
  $('problems').replaceChildren(...problems.map((problem) => createText('li', t(problem))));
  showRooms(power === 'on', answer.rooms);
}

function showRooms(on, rooms) {
  const items = rooms.map(({ name, members }) => {
    const item = document.createElement('div');
    const people = members.map((member) => member.name).join(', ') || t('empty_room');
    item.append(createText('strong', name), createText('p', people));
    return item;
  });
  if (on && !rooms.length) items.push(createText('p', t('no_rooms')));
  $('rooms').replaceChildren(...items);
}

function createText(tag, text) {
  const element = document.createElement(tag);
  element.textContent = text;
  return element;
}

$('power').onclick = () => update(status.power === 'off' ? '/turn-on' : '/turn-off');
$('open').onclick = () => update('/open');
$('set-up-link').onclick = () => update('/set-up-link');
$('copy').onclick = async () => {
  await navigator.clipboard.writeText(status.link);
  $('copy').textContent = t('link_copied');
  setTimeout(() => { $('copy').textContent = t('copy_site_link'); }, 2000);
};

await update('/status');
setInterval(() => update('/status'), 1000);
