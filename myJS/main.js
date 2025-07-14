
// Accordion toggle
document.querySelectorAll(".accordion-header").forEach(button => {
  button.addEventListener("click", () => {
    const item = button.parentElement;
    const isOpen = item.classList.contains("active");

    // Close all
    document.querySelectorAll(".accordion-item").forEach(i => i.classList.remove("active"));

    // Open clicked one
    if (!isOpen) {
      item.classList.add("active");
    }
  })
});

// Scroll-based animation observer
const revealObserver = new IntersectionObserver(entries => {
  entries.forEach(entry => {
    if (entry.isIntersecting) {
      entry.target.classList.add("visible");

      // Animate top border + each question line
      if (entry.target.classList.contains("top-line") || entry.target.classList.contains("question-line")) {
        entry.target.classList.add("animate");
      }
    } else {
      entry.target.classList.remove("visible");

      if (entry.target.classList.contains("top-line") || entry.target.classList.contains("question-line")) {
        entry.target.classList.remove("animate");
      }
    }
  });
}, { threshold: 0.2 });

// Observe all reveal elements
document.querySelectorAll('.reveal-on-scroll, .top-line, .question-line').forEach(el => {
  revealObserver.observe(el);
});

