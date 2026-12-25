import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { render, source } from './render.js';

const pages = Object.keys(JSON.parse(source('pages.json')));
const tag = JSON.parse(source('release.json')).tag;

for (const page of pages) {
  test(page + ' builds with valid internal links and assets', () => {
    const html = readFileSync('dist/' + page + '.html', 'utf8');
    assert.equal(html, render(page));
    assert.doesNotMatch(html, /\{\{\w+\}\}/);
    for (const [, link] of html.matchAll(/(?:href|src)="([^"]+)"/g)) {
      if (link.startsWith('https://')) continue;
      const [file, anchor] = link.split('#');
      const path = 'dist/' + (file || page + '.html');
      assert.ok(existsSync(path), 'Missing ' + link);
      if (anchor) assert.ok(readFileSync(path, 'utf8').includes('id="' + anchor + '"'), link);
    }
    if (page === 'index' || page === 'downloads') {
      for (const name of ['setup.exe', 'portable.zip']) {
        assert.ok(html.includes('/download/' + tag + '/Stow-' + tag + '-windows-x64-' + name));
      }
    }
  });
}
