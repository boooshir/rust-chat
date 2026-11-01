import { createFileRoute, Link } from '@tanstack/react-router'

export const Route = createFileRoute('/')({ component: Home })

function Home() {
  return (
    <div className="min-h-screen bg-linear-to-br from-slate-900 via-slate-800 to-slate-900 flex items-center justify-center p-6">
      <div className="max-w-md w-full text-center space-y-8">
        <div className="space-y-3">
          <h1 className="text-4xl font-bold tracking-tight text-white">
            Real-time Chat
          </h1>
          <p className="text-slate-400 text-lg">
            Built with <span className="text-emerald-400">Rust</span> (Tokio +
            Axum) + <span className="text-sky-400">React</span> (TanStack
            Router)
          </p>
        </div>

        <Link
          to="/chat"
          className="inline-flex items-center gap-2 px-8 py-3.5 bg-emerald-500 hover:bg-emerald-400 text-slate-900 font-semibold rounded-xl transition-all duration-200 shadow-lg shadow-emerald-500/20 hover:shadow-emerald-400/30 hover:-translate-y-0.5"
        >
          Enter Chat
          <span className="text-xl">→</span>
        </Link>
      </div>
    </div>
  )
}
