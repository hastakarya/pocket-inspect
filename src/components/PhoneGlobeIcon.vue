<!-- Fallback for a WebView page without a favicon: a web page inside an app on the phone -->
<template>
  <svg
    width="16"
    height="16"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="2"
    aria-hidden="true"
  >
    <rect x="3" y="1" width="12" height="20" rx="2.5" />
    <path d="M7.5 4.5h3" />
    <!-- Clears the phone's outline behind the globe; the tile's background shows through -->
    <circle cx="16.5" cy="16.5" r="7.5" fill="var(--bg)" stroke="none" />
    <g stroke-width="1.75">
      <circle cx="16.5" cy="16.5" r="6" stroke-width="2" />
      <path d="M10.5 16.5h12" />
      <path
        d="M16.5 10.5c1.5 1.6 2.3 3.8 2.3 6s-.8 4.4-2.3 6c-1.5-1.6-2.3-3.8-2.3-6s.8-4.4 2.3-6z"
      />
    </g>
  </svg>
</template>
