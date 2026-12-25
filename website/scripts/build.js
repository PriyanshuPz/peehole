import { cpSync, mkdirSync, writeFileSync } from 'node:fs';
import { render, source } from './render.js';

const pages = Object.keys(JSON.parse(source('pages.json')));
const output = pages.map(page => [page, render(page)]);

mkdirSync('dist', { recursive: true });
cpSync('src/public', 'dist', { recursive: true });
for (const [page, html] of output) {
  writeFileSync('dist/' + page + '.html', html);
  console.log('Built ' + page + '.html');
}
