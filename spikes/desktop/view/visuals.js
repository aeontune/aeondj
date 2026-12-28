const canvas = document.querySelector('canvas');
const context = canvas.getContext('2d');

function draw(timestamp) {
  const phase = timestamp / 800;
  context.fillStyle = '#101b20';
  context.fillRect(0, 0, canvas.width, canvas.height);
  for (let line = 0; line < 48; line++) {
    context.beginPath();
    context.strokeStyle = `hsl(${140 + line * 3} 55% 60% / 65%)`;
    for (let x = 0; x <= canvas.width; x += 8) {
      const y = 44 + line * 5 + 32 * Math.sin(x / 60 + phase + line / 11);
      context.lineTo(x, y);
    }
    context.stroke();
  }
  requestAnimationFrame(draw);
}

requestAnimationFrame(draw);
