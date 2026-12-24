// Use one native dialog for the project card and the existing certificate references.
(() => {
  const dialog = document.getElementById('feetech-proof');
  const card = document.querySelector('.project-cards .feetech-certificate');
  const sheet = dialog.querySelector('.proof-sheet');
  const image = sheet.querySelector('img');
  const zoom = dialog.querySelector('.proof-zoom');

  const url = new URL(image.srcset.split(' ')[0], document.baseURI).href;
  // Older browsers can support <dialog> without supporting commandfor yet.
  const open = event => {
    event.preventDefault();
    dialog.showModal();
  };
  if (!('commandForElement' in card)) card.addEventListener('click', open);
  for (const link of document.links) {
    if (link.href !== url) continue;
    link.setAttribute('aria-haspopup', 'dialog');
    link.addEventListener('click', open);
  }

  const setZoom = active => {
    dialog.classList.toggle('actual-size', active);
    zoom.setAttribute('aria-pressed', String(active));
    sheet.scrollTo(0, 0);
  };
  zoom.hidden = false;
  zoom.addEventListener('click', () => setZoom(!dialog.classList.contains('actual-size')));
  dialog.addEventListener('close', () => setZoom(false));

  // The dialog has no padding, so only backdrop clicks target the dialog itself.
  if (!('closedBy' in dialog)) {
    dialog.addEventListener('click', event => {
      if (event.target === dialog) dialog.close();
    });
  }
})();
