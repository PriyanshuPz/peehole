import { readFileSync } from 'node:fs';

const SITE_URL = 'https://stow.p8labs.in';

export function source(path) {
  return readFileSync('src/' + path, 'utf8').trim();
}

function escapeHtml(value) {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('"', '&quot;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;');
}

function fill(template, values) {
  return template.replace(/( *)\{\{(\w+)\}\}/g, (_, spaces, name) => {
    if (!Object.hasOwn(values, name)) {
      throw new Error('Unknown template field: ' + name);
    }

    return spaces + values[name].replaceAll('\n', '\n' + spaces);
  });
}

export function render(page) {
  const { title, description, scripts = [] } =
    JSON.parse(source('pages.json'))[page];

  const fallback = JSON.parse(source('release.json'));
  const partial = name => source('partials/' + name + '.html');

  const canonical = page === 'index'
    ? `${SITE_URL}/`
    : `${SITE_URL}/${page}.html`;

  const metadata = {
    title: escapeHtml(title),
    description: escapeHtml(description),
    canonical: escapeHtml(canonical),
    site_url: SITE_URL
  };

  const content = fill(source('pages/' + page + '.html'), {
    tag: fallback.tag,
    release: fill(partial('release'), fallback)
  });

  const html = fill(source('layout.html'), {
    ...metadata,
    social: fill(partial('social'), metadata),
    header: partial('header'),
    nav: partial('nav'),
    aside: partial('aside'),
    footer: partial('footer'),
    content,
    scripts: scripts
      .map(file => '<script src="' + escapeHtml(file) + '"></script>')
      .join('\n')
  });

  const current = 'href="' + page + '.html"';

  return html.replaceAll(
    current,
    'aria-current="page" ' + current
  ) + '\n';
}