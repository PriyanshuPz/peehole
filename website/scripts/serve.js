import { createServer } from 'node:http';
import { readFileSync, existsSync } from 'node:fs';
import { extname } from 'node:path';
import { render, source } from './render.js';

const dev = process.argv.includes('--dev');
const port = Number(process.env.PORT || (dev ? 5173 : 4173));
const types = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.png': 'image/png'
};

if (!dev && !existsSync('dist/index.html')) {
  throw new Error('Run npm run build before previewing dist/.');
}

createServer((request, response) => {
  try {
    const url = new URL(request.url, 'http://localhost');
    const file = url.pathname.slice(1) || 'index.html';
    const type = types[extname(file)];
    if (!type || !/^(assets\/)?[\w-]+\.\w+$/.test(file)) {
      response.writeHead(404).end('Not found');
      return;
    }

    // Read source on each request so a refresh picks up saved edits.
    let body;
    if (dev && file.endsWith('.html')) {
      const page = file.slice(0, -5);
      if (!Object.hasOwn(JSON.parse(source('pages.json')), page)) {
        response.writeHead(404).end('Unknown page');
        return;
      }
      body = render(page);
    } else {
      body = readFileSync((dev ? 'src/public/' : 'dist/') + file);
    }
    response.writeHead(200, { 'Content-Type': type, 'Cache-Control': 'no-store' });
    response.end(body);
  } catch (error) {
    console.error(error.message);
    response.writeHead(error.code === 'ENOENT' ? 404 : 500).end(error.message);
  }
}).listen(port, '127.0.0.1', () => {
  console.log('Stow ' + (dev ? 'development' : 'preview') + ' at http://127.0.0.1:' + port);
});
