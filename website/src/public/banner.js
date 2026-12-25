// Draw the header at its native resolution. CSS scales the pixels to fit.
(() => {
  const canvas = document.querySelector('canvas');
  const context = canvas.getContext('2d');
  const { width, height } = canvas;

  // A fixed seed keeps the stars, ridgelines and trees identical on every page.
  let seed = 42;

  function random() {
    seed = (seed * 16807) % 2147483647;
    return seed / 2147483647;
  }

  function rectangle(x, y, w, h, color) {
    context.fillStyle = color;
    context.fillRect(Math.floor(x), Math.floor(y), Math.floor(w), Math.floor(h));
  }

  function drawSky() {
    const palette = [
      '#092453', '#123568', '#17477e', '#28639b', '#457fb0',
      '#70a0c3', '#a0c0cf', '#ffd29b', '#ffae77'
    ];

    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const glow = (y + 11) / 8 - Math.abs(x - 393) / 46;
        const dither = ((x + y) % 2) * 0.36;
        const index = Math.floor(Math.max(0, Math.min(8, glow)) + dither);
        rectangle(x, y, 1, 1, palette[index]);
      }
    }

    for (let i = 0; i < 85; i++) {
      const x = random() * width;
      const y = random() * 34;
      if (Math.abs(x - 393) < 35) continue;

      rectangle(x, y, 1, 1, '#c5eafa');
      if (i % 10 === 0) {
        rectangle(x - 1, y, 3, 1, 'white');
        rectangle(x, y - 1, 1, 3, 'white');
      }
    }
  }

  function drawSunAndClouds() {
    for (let y = -13; y <= 13; y++) {
      const halfWidth = Math.round(Math.sqrt(176 - y * y));
      rectangle(392 - halfWidth, 36 + y, 2 * halfWidth, 1, '#fff4b9');
    }

    for (let i = 0; i < 22; i++) {
      const x = 230 + random() * 290;
      const y = 20 + random() * 24;
      const color = y > 34 ? '#ffdcaa' : '#adcde3';
      for (let j = 0; j < 5; j++) {
        rectangle(x + random() * 23, y + random() * 3, random() * 22 + 3, 1, color);
      }
    }
  }

  // Interpolate each pair of [x, y] points, then add texture one column at a time.
  function drawRidge(points, base, highlight, snow = false) {
    for (let i = 1; i < points.length; i++) {
      const [left, start] = points[i - 1];
      const [right, end] = points[i];
      const rising = end < start;

      for (let x = left; x < right; x++) {
        const slope = start + (end - start) * (x - left) / (right - left);
        const y = Math.round(slope + Math.sin(x * 0.5) * 0.9 + random() * 1.6);
        rectangle(x, y, 1, height, base);

        if (rising) {
          const light = (x - left) * 0.42 + Math.sin(x * 0.34) * 3 + random() * 4;
          rectangle(x, y, 1, Math.max(0, light), highlight);
        }

        if (snow && y < 37) {
          const depth = (37 - y) * (rising ? 0.95 : 0.32);
          const texture = Math.sin(x * 0.75) * 2 + random() * 2;
          rectangle(x, y, 1, Math.max(0, depth + texture), rising ? '#eff5f4' : '#b3cde1');
        }
      }
    }
  }

  function drawForest() {
    const color = '#09264c';
    for (let x = 0; x < width; x++) {
      const ground = 64 + 6 * Math.cos((x - 366) / 42) - Math.max(0, x - 435) * 0.23;
      rectangle(x, ground, 1, 45, color);
      if (random() >= 0.34) continue;

      const treeHeight = 3 + random() * 9 + (x > 468 ? random() * 28 : 0);
      for (let row = 0; row < treeHeight; row++) {
        const branches = Math.floor(row * 0.16 * (0.5 + (row % 5) / 6));
        rectangle(x - branches, ground - treeHeight + row, 2 * branches + 1, 1, color);
      }
    }
  }

  drawSky();
  drawSunAndClouds();

  drawRidge([
    [0, 68], [214, 59], [248, 43], [264, 48], [301, 26], [311, 33], [335, 15],
    [366, 44], [378, 39], [405, 52], [451, 23], [476, 43], [503, 33], [520, 48]
  ], '#345588', '#668db4', true);

  drawRidge([
    [0, 70], [184, 61], [225, 49], [240, 53], [270, 38], [298, 57],
    [329, 43], [377, 62], [412, 49], [421, 51], [477, 33], [520, 47]
  ], '#183d6a', '#2b6089');

  drawForest();
})();
