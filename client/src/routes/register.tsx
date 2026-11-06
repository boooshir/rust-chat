import { isLoggedIn } from '#/lib/auth'
import {
  createFileRoute,
  Link,
  redirect,
  useRouter,
} from '@tanstack/react-router'
import React from 'react'

export const Route = createFileRoute('/register')({
  beforeLoad: async () => {
    const res = await isLoggedIn()
    if (!res.ok) {
      return
    } else {
      throw redirect({ to: res.redirectTo })
    }
  },
  component: RouteComponent,
  loader: () => {},
})

function RouteComponent() {
  const [username, setUsername] = React.useState('')
  const [password, setPassword] = React.useState('')
  const [error, setError] = React.useState('')
  const [loading, setLoading] = React.useState(false)
  const router = useRouter()

  const handleLogin = async (e: React.SubmitEvent) => {
    e.preventDefault()
    setError('')
    setLoading(true)
    const API_URL = import.meta.env.VITE_API_URL
    try {
      const res = await fetch(`http://${API_URL}/api/register`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        credentials: 'include',
        body: JSON.stringify({ username, password }),
      })

      if (!res.ok) {
        setError('Invalid username or password')
        return
      }
      const data = await res.json()
      localStorage.setItem('username', data.username)
      router.navigate({ to: '/' })
    } catch {
      setError('Server error')
    } finally {
      setLoading(false)
    }
  }
  return (
    <div className="min-h-screen bg-slate-900 flex items-center justify-center p-6">
      <form
        onSubmit={handleLogin}
        className="w-full max-w-sm space-y-5 bg-slate-800 p-8 rounded-2xl"
      >
        <h1 className="text-2xl font-bold text-white text-center">Register</h1>
        {error && (
          <div className="text-sm text-red-400 bg-red-500/10 p-3 rounded-lg">
            {error}
          </div>
        )}
        <input
          type="text"
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          placeholder="Username"
          className="w-full px-4 py-3 bg-slate-900 border border-slate-700 text-slate-50 rounded-xl"
          required
        />
        <input
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          placeholder="Password"
          className="w-full px-4 py-3 bg-slate-900 border border-slate-700 text-slate-50 rounded-xl"
          required
        />
        <button
          type="submit"
          disabled={loading}
          className="w-full py-3 bg-emerald-500 hover:bg-emerald-400 text-slate-900 font-semibold rounded-xl disabled:opacity-50"
        >
          {loading ? 'Registering...' : 'Register'}
        </button>
        <p className="text-center text-ms text-slate-400">
          Already have account?{' '}
          <Link to="/login" className="text-emerald-400 hover:underline">
            Login
          </Link>
        </p>
      </form>
    </div>
  )
}
