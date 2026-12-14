export function closeModals() {
  document.querySelectorAll('.modal-backdrop.open').forEach(el => el.classList.remove('open'));
}

export function openModal(id) {
  closeModals();
  const el = document.getElementById(id);
  if (el) el.classList.add('open');
}
