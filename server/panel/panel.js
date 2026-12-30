import { language, languages, setLanguage, showTexts, t } from './i18n.js';

const $ = (id) => document.getElementById(id);
let status;
let shownReports;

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
  const { power, address, problems } = status;
  $('state').textContent = t(`server_${power}`);
  $('power').textContent = t(power === 'off' ? 'turn_on' : 'turn_off');
  $('power').classList.toggle('primary', power === 'off');
  $('address-box').hidden = power !== 'on';
  $('address').textContent = address;
  $('set-up-address').hidden = !problems.includes('no_fixed_address');
  $('problems').replaceChildren(...problems.map((problem) => createText('li', t(problem))));
  showRooms(power === 'on', answer.rooms);
  showReports(answer.reports);
}

function showRooms(on, rooms) {
  const items = rooms.map(({ code, name, members }) => {
    const item = document.createElement('div');
    const people = members.map((member) => member.name).join(', ') || t('empty_room');
    const label = createText('span', code);
    label.className = 'code';
    item.append(createText('strong', name), label, createText('p', people));
    return item;
  });
  if (on && !rooms.length) items.push(createText('p', t('no_rooms')));
  $('rooms').replaceChildren(...items);
}

// Only when there is something new, or the text that the person selected to copy would be let go.
function showReports(reports) {
  const wanted = `${language} ${reports[0]?.time} ${reports.length}`;
  if (wanted === shownReports) return;
  shownReports = wanted;

  $('reports').hidden = !reports.length;
  $('report-list').replaceChildren(...reports.map(({ time, name, device, problem, detail }) => {
    const item = document.createElement('li');
    const when = new Date(time).toLocaleTimeString(language);
    item.append(
      createText('p', `${when} · ${name} · ${t(device)}`),
      createText('strong', t(problem)),
      createText('p', detail),
    );
    return item;
  }));
}

function createText(tag, text) {
  const element = document.createElement(tag);
  element.textContent = text;
  return element;
}

$('power').onclick = () => update(status.power === 'off' ? '/turn-on' : '/turn-off');
$('set-up-address').onclick = () => update('/set-up-address');
$('copy').onclick = async () => {
  await navigator.clipboard.writeText(status.address);
  $('copy').textContent = t('copied');
  setTimeout(() => { $('copy').textContent = t('copy_address'); }, 2000);
};

await update('/status');
setInterval(() => update('/status'), 1000);
