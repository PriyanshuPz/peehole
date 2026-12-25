// Interactive shelf demo. Searches only the sample items in index.html.
const shelf = document.querySelector('.shelf');
const search = document.querySelector('#shelf-search');
const items = [...document.querySelectorAll('.item')];
const count = document.querySelector('#count');
const empty = document.querySelector('#empty');
const preview = document.querySelector('#preview');
const closeButton = document.querySelector('#close-preview');
let selected = null;

function select(item) {
  selected = item;
  for (const card of items) {
    const active = card === item;
    card.classList.toggle('selected', active);
    card.setAttribute('aria-pressed', String(active));
  }
}

function showPreview(item) {
  select(item);
  const { name, kind, body } = item.dataset;
  document.querySelector('#preview-title').textContent = name;
  document.querySelector('#preview-kind').textContent = kind;
  document.querySelector('#preview-content').textContent = body;
  preview.hidden = false;
  closeButton.focus();
}

function closePreview() {
  preview.hidden = true;
  if (selected && !selected.hidden) selected.focus();
}

function filterItems() {
  const query = search.value.trim().toLowerCase();
  let visible = 0;

  for (const item of items) {
    const { name, kind, body } = item.dataset;
    const matches = [name, kind, body].some(text => text.toLowerCase().includes(query));
    item.hidden = !matches;
    if (matches) visible++;
  }

  count.textContent = visible + (visible === 1 ? ' item' : ' items');
  empty.hidden = visible !== 0;
  if (selected?.hidden) select(null);
}

for (const item of items) {
  item.setAttribute('aria-pressed', 'false');
  item.addEventListener('click', () => showPreview(item));
}

search.addEventListener('input', filterItems);
closeButton.addEventListener('click', closePreview);

shelf.addEventListener('keydown', event => {
  if (event.key === 'Escape' && !preview.hidden) {
    event.preventDefault();
    closePreview();
  }

  if (event.target === search && event.key === 'Enter') {
    const matches = items.filter(item => !item.hidden);
    if (matches.length === 1) {
      event.preventDefault();
      showPreview(matches[0]);
    }
  }

  // The close button is the only focusable control in the preview.
  if (event.key === 'Tab' && !preview.hidden) {
    event.preventDefault();
    closeButton.focus();
  }
});
