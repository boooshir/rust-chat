import { createFileRoute, Link, useRouter } from '@tanstack/react-router'
import React from 'react'

export const Route = createFileRoute('/rooms/create')({
  component: RouteComponent,
})

function RouteComponent() {
  const [name, setName] = React.useState('')
  const [password, setPassword] = React.useState('')
  const [inviteCode, setInviteCode] = React.useState<string | null>(null)
  const [roomId, setRoomId] = React.useState<string | null>(null)
  const [error, setError] = React.useState('')
  const [loading, setLoading] = React.useState(false)
  const router = useRouter()

  const handleCreate = async (e: React.SubmitEvent) => {
    e.preventDefault()
    setError('')
    setLoading(true)

    const API_URL = import.meta.env.VITE_API_URL
    try {
      const res = await fetch(`http://${API_URL}/api/rooms`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        credentials: 'include',
        body: JSON.stringify({
          name: name.trim(),
          password: password.trim() ? password.trim() : null,
        }),
      })
      if (!res.ok) {
        setError('Failed to create room')
        return
      }

      const data = await res.json()
      console.log(data)
      setInviteCode(data.invite_code)
      setRoomId(data.id)
    } catch {
      setError('cannot connect to server')
    } finally {
      setLoading(false)
    }
  }

  if (inviteCode && roomId) {
    return (
      <div className="min-h-screen bg-slate-900 flex items-center justify-center p-6">
        <div className="w-full max-w-md space-y-6 bg-slate-800/80 border border-slate-700 rounded-2xl p-8 text-center">
          <h1 className="text-2xl font-bold text-white">Room Created</h1>
          <p className="text-slate-400">Share this invite code with friends</p>

          <div className="text-3xl font-mono tracking-widest text-emerald-400 bg-slate-900 py-4 rounded-xl">
            {inviteCode}
          </div>
          {/* add params roomId */}
          <button
            onClick={() =>
              router.navigate({
                to: '/chat/$roomId',
                params: { roomId: roomId },
              })
            }
            className="w-full py-3 bg-emerald-500 hover:bg-emerald-400 text-slate-900 font-semibold rounded-xl"
          >
            Enter room
          </button>
          <Link
            to="/"
            className="block text-sm text-slate-400 hover:text-white"
          >
            Back to home
          </Link>
        </div>
      </div>
    )
  }
  return (
    <div className="min-h-screen bg-slate-900 flex items-center justify-center p-6">
      <form
        onSubmit={handleCreate}
        className="w-full max-w-sm space-y-5 bg-slate-800/80 border border-slate-700 rounded-2xl p-8"
      >
        <h1 className="text-2xl font-bold text-white text-center">
          Create Room
        </h1>
        {error && (
          <div className="text-sm text-red-400 bg-red-500/10 border border-red-500/20 p-3 rounded-xl">
            {error}
          </div>
        )}
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Room name"
          className="w-full px-4 py-3 bg-slate-900 border border-slate-700 rounded-xl text-white"
          required
        />

        <input
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          placeholder="Password (optional)"
          className="w-full px-4 py-3 bg-slate-900 border border-slate-700 rounded-xl text-white"
        />

        <button
          type="submit"
          disabled={loading}
          className="w-full py-3 bg-emerald-500 hover:bg-emerald-400 disabled:bg-slate-700 text-slate-900 font-semibold rounded-xl"
        >
          {loading ? 'Creating...' : 'Create Room'}
        </button>

        <Link
          to="/"
          className="block text-center text-sm text-slate-400 hover:text-white"
        >
          Cancel
        </Link>
      </form>
    </div>
  )
}
