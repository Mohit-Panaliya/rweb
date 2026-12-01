import preset, { content } from 'frappe-ui/tailwind'

/** @type {import('tailwindcss').Config} */
export default {
  presets: [preset],
  content: [...content, './index.html', './src/**/*.{vue,js,ts}'],
  theme: {
    extend: {
      colors: {
        primary: {
          DEFAULT: '#2490ef',
          hover: '#1a7fdb',
          active: '#1573c8',
          light: '#eaf4fe',
          border: '#bcdcfb',
        },
        canvas: '#f5f7fa',
        surface: '#ffffff',
        sidebar: '#f7f8f9',
        hover: '#f3f5f7',
        ink: { DEFAULT: '#1f272e', soft: '#4c5a67' },
        muted: '#74808b',
        faint: '#98a1ab',
        line: { DEFAULT: '#e2e6ea', soft: '#eef1f3' },
        field: { border: '#d1d8dd' },
        ok: { DEFAULT: '#1f9d55', bg: '#e6f7ee' },
        warn: { DEFAULT: '#b7791f', bg: '#fdf6e3' },
        danger: { DEFAULT: '#e03636', bg: '#fdeeee', border: '#f5c2c2' },
        indigo: { DEFAULT: '#6c5ce7', bg: '#efeefe' },
      },
      fontFamily: {
        sans: [
          'Inter',
          '-apple-system',
          'BlinkMacSystemFont',
          '"Segoe UI"',
          'Roboto',
          '"Helvetica Neue"',
          'Arial',
          'sans-serif',
        ],
        mono: ['ui-monospace', 'SFMono-Regular', 'Menlo', 'Consolas', 'monospace'],
      },
    },
  },
}
