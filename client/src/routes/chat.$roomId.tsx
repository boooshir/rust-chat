import { fetchUser } from '#/lib/auth.ts'
import { formatTime } from '#/lib/time-formater'
import {
  createFileRoute,
  Link,
  redirect,
  useParams,
  useRouter,
} from '@tanstack/react-router'
import React from 'react'
import { toast } from 'react-hot-toast'

export const Route = createFileRoute('/chat/$roomId')({
  beforeLoad: async ({ location }) => {
    try {
      const user = await fetchUser()
      return { user }
    } catch (error) {
      throw redirect({
        to: '/login',
        search: {
          redirect: location.href,
        },
      })
    }
  },
  loader: async ({ params }) => {
    try {
      const protocol = window.location.protocol === 'https' ? 'https' : 'http'
      const API_URL = import.meta.env.VITE_API_URL
      const res = await fetch(
        `${protocol}://${API_URL}/api/rooms/${params.roomId}`,
        {
          method: 'GET',
          credentials: 'include',
        },
      )
      if (!res.ok) {
        throw Error('NOT_FOUND')
      }
      const data = await res.json()
      return { room: data }
    } catch {
      throw Error('NOT_FOUND')
    }
  },
  component: RouteComponent,

  pendingComponent: () => {
    return (
      <div className="min-h-screen bg-slate-900 text-slate-50 flex items-center justify-center p-6">
        Loading chat...
      </div>
    )
  },
})

type ChatMessage =
  | {
      type: 'chat'
      id: string
      username: string
      content: string
      timestamp: string
      edited?: boolean
    }
  | {
      type: 'system'
      content: string
      timestamp?: string
    }

type ClientEvent =
  | { type: 'chat'; content: string }
  | { type: 'typing' }
  | { type: 'edit_message'; id: string; content: string }
  | { type: 'delete_message'; id: string }
function RouteComponent() {
  const { roomId } = useParams({ from: '/chat/$roomId' })
  const { room } = Route.useLoaderData()
  const [messages, setMessages] = React.useState<ChatMessage[]>([])
  const [input, setInput] = React.useState('')
  const [username] = React.useState(
    () => localStorage.getItem('username') || 'Anonymouse',
  )
  const [onlineUsers, setOnlineUsers] = React.useState<string[]>([])
  const [connectionStatus, setConnectionStatus] = React.useState<
    'connecting' | 'connected' | 'disconnected' | 'reconnecting'
  >('connecting')
  const [typingUsers, setTypingUsers] = React.useState<string[]>([])

  // start editing
  const [editingId, setEditingId] = React.useState<string | null>(null)
  const [editingText, setEditingText] = React.useState('')

  const ws = React.useRef<WebSocket | null>(null)
  const reconnectionAttempt = React.useRef(0)
  const shouldReconnect = React.useRef(true)
  const usernameRef = React.useRef(username)
  const messagesEndRef = React.useRef<HTMLDivElement>(null)
  const router = useRouter()
  // Auto scroll to bottom
  React.useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' })
  }, [messages])

  const connect = () => {
    if (ws.current) {
      ws.current.close()
    }

    const wsProtocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
    const wsHost = window.location.hostname
    const socket = new WebSocket(`${wsProtocol}//${wsHost}:3001/ws/${roomId}`)

    setConnectionStatus(
      reconnectionAttempt.current > 0 ? 'reconnecting' : 'connecting',
    )

    socket.onopen = () => {
      console.log('WebScoket connected to roomId:', roomId)
      setConnectionStatus('connected')
      reconnectionAttempt.current = 0
    }

    socket.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data)

        if (msg.type === 'online_users') {
          setOnlineUsers(msg.users)
          return
        }

        if (msg.type === 'typing') {
          // don't show own typing

          if (msg.username === usernameRef.current) return
          setTypingUsers((prev) => {
            if (prev.includes(msg.username)) return prev
            return [...prev, msg.username]
          })

          setTimeout(() => {
            setTypingUsers((prev) => prev.filter((u) => u !== msg.username))
          }, 2500)
          return
        }

        if (msg.type === 'message_updated') {
          const updatedId = String(msg.id)
          console.log('message : ', msg)
          setMessages((prev) =>
            prev.map((m) =>
              m.type === 'chat' && m.id === updatedId
                ? {
                    ...m,
                    content: msg.content,
                    timestamp: msg.timestamp,
                    edited: true,
                  }
                : m,
            ),
          )
          return
        }

        if (msg.type === 'message_deleted') {
          const deletedId = String(msg.id)
          setMessages((prev) =>
            prev.map((m) =>
              m.type === 'chat' && m.id === deletedId
                ? { ...m, content: 'This message was deleted', edited: false }
                : m,
            ),
          )
          return
        }

        if (msg.type === 'chat') {
          const incoming = {
            ...msg,
            type: 'chat' as const,
            id: String(msg.id),
            username: String(msg.username),
            content: String(msg.content),
            timestamp: String(msg.timestamp),
            edited: Boolean(msg.edited),
          }

          setMessages((prev) => {
            if (prev.some((m) => m.type === 'chat' && m.id === incoming.id)) {
              return prev
            }
            return [...prev, incoming]
          })
          return
        }

        if (msg.type === 'system') {
          setMessages((prev) => [...prev, msg])
          return
        }
        if (msg.type === 'error') {
          toast.error(msg.content || 'Somethink went wrong')
          return
        }
      } catch (e) {
        console.log('Failed to parse message', e)
      }
    }

    socket.onclose = () => {
      console.log('WebSocket closed')
      setConnectionStatus('disconnected')
      ws.current = null

      if (!shouldReconnect.current) return

      // Exponential backoff: 1s,2s,4s,8s.... max 30s
      const delay = Math.min(1000 * 2 ** reconnectionAttempt.current, 30000)
      reconnectionAttempt.current += 1

      console.log(
        `Reconnecting in ${delay}ms... (attempt ${reconnectionAttempt.current})`,
      )

      setTimeout(() => {
        if (shouldReconnect.current) {
          connect()
        }
      }, delay)
    }
    socket.onerror = (err) => {
      console.error('WebSocket error', err)
    }

    ws.current = socket
  }
  React.useEffect(() => {
    shouldReconnect.current = false
    if (ws.current) {
      ws.current.onclose = null
      ws.current.close()
    }
    setMessages([])
    setOnlineUsers([])
    setTypingUsers([])
    // hasJoinedRef.current = false

    shouldReconnect.current = true
    reconnectionAttempt.current = 0
    connect()
  }, [roomId])

  const sendMessage = () => {
    if (
      !input.trim() ||
      !ws.current ||
      ws.current.readyState !== WebSocket.OPEN
    )
      return

    const message: ClientEvent = {
      type: 'chat',
      content: input.trim(),
    }

    // send as JSON string
    ws.current.send(JSON.stringify(message))
    setInput('')
  }

  const handleTyping = () => {
    if (!ws.current || connectionStatus !== 'connected' || !username) return
    ws.current.send(
      JSON.stringify({
        type: 'typing',
      }),
    )
  }
  const editingIdRef = React.useRef<string | null>(null)

  const startEdit = (msg: Extract<ChatMessage, { type: 'chat' }>) => {
    const id = msg.id
    editingIdRef.current = id
    setEditingId(id)
    setEditingText(msg.content)
  }

  const submitEdit = () => {
    if (!editingText.trim() || !ws.current) return
    if (ws.current.readyState !== WebSocket.OPEN) return

    const payload: ClientEvent = {
      type: 'edit_message',
      id: String(editingId),
      content: editingText.trim(),
    }
    console.log('Sending edit payload:', payload)
    ws.current.send(JSON.stringify(payload))
    setEditingId(null)
    setEditingText('')
  }

  const deleteMessage = (id: string) => {
    if (!ws.current) return

    const payload: ClientEvent = {
      type: 'delete_message',
      id,
    }

    ws.current.send(JSON.stringify(payload))
  }

  const handleLogout = async () => {
    const API_URL = import.meta.env.VITE_API_URL
    const res = await fetch(`http://${API_URL}/api/logout`, {
      method: 'POST',
      credentials: 'include',
    })
    if (!res.ok) {
      alert(res.statusText)
    } else {
      localStorage.removeItem('username')
      router.navigate({ to: '/login' })
    }
  }
  // console.log(messages.filter((m) => m.type === 'chat'))
  return (
    <div className="min-h-screen bg-slate-950 text-white flex flex-col">
      <header className="sticky top-0 z-20 border-b border-slate-800 bg-slate-950/90 backdrop-blur">
        <div className="max-w-3xl mx-auto px-4 py-3 flex items-center justify-between gap-3">
          <div className="flex gap-2 items-center">
            <Link
              to={'/rooms'}
              className="text-xs p-1.5 rounded-full bg-slate-800 hover:bg-slate-700"
            >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                className="lucide lucide-chevron-left preview-icon"
              >
                <path d="m15 18-6-6 6-6" />
              </svg>
            </Link>
            <div>
              <h1 className="font-semibold">{room.name}</h1>
              <p className="text-xs text-slate-500">Room chat</p>
              <p className="text-xs text-slate-400">
                Invite:{' '}
                <span className="font-mono text-emerald-400">
                  {room.invite_code}
                </span>
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <span
              className={`text-xs px-2.5 py-1 rounded-full ${
                connectionStatus === 'connected'
                  ? 'bg-emerald-500/15 text-emerald-400'
                  : 'bg-amber-500/15 text-amber-400'
              }`}
            >
              {connectionStatus}
            </span>

            <button
              onClick={handleLogout}
              className="text-xs px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700"
            >
              Logout
            </button>
          </div>
        </div>
      </header>
      {/* Online users */}
      <div className="max-w-3xl mx-auto w-full px-4 pt-3">
        <div className="text-xs text-slate-400 mb-2">
          Online ({onlineUsers.length})
        </div>
        <div className="flex flex-wrap gap-2">
          {onlineUsers.map((user) => (
            <span
              key={user}
              className={`text-xs px-2.5 py-1 rounded-full ${
                user === username
                  ? 'bg-emerald-500/20 text-emerald-300'
                  : 'bg-slate-800 text-slate-300'
              }`}
            >
              {user === username ? `${user} (you)` : user}
            </span>
          ))}
        </div>
      </div>
      {/* Messages */}
      <main className="flex-1 overflow-y-auto">
        <div className="max-w-3xl mx-auto px-4 py-4 space-y-3">
          {messages.length === 0 && (
            <div className="text-center text-slate-500 py-16">
              No messages yet. Say hello 👋
            </div>
          )}

          {messages.map((msg, i) => {
            if (msg.type === 'system') {
              return (
                <div key={`system-${i}`} className="flex justify-center">
                  <span className="text-[11px] text-slate-500 bg-slate-900 border border-slate-800 px-3 py-1 rounded-full">
                    {msg.content}
                  </span>
                </div>
              )
            }

            return (
              <div
                key={msg.id}
                className={`flex ${msg.username === username ? 'justify-end' : 'justify-start'}`}
              >
                <div className="max-w-[80%] rounded-2xl px-4 py-2.5 bg-slate-800">
                  {msg.username !== username && (
                    <div className="text-xs text-emerald-400 mb-1">
                      {msg.username}
                    </div>
                  )}

                  {editingId === msg.id ? (
                    <div className="space-y-2">
                      <input
                        value={editingText}
                        onChange={(e) => setEditingText(e.target.value)}
                        className="w-full px-2 py-1 rounded bg-slate-900 text-sm"
                        onKeyDown={(e) => {
                          if (e.key === 'Enter') {
                            e.preventDefault()
                            e.stopPropagation()
                            submitEdit()
                          }
                          if (e.key === 'Escape') {
                            e.preventDefault()
                            e.stopPropagation()
                            setEditingId(null)
                            setEditingText('')
                          }
                        }}
                        autoFocus
                      />
                      <div className="flex gap-2 text-xs">
                        <button onClick={submitEdit}>Save</button>
                        <button
                          onClick={() => {
                            setEditingId(null)
                            setEditingText('')
                          }}
                        >
                          Cancel
                        </button>
                      </div>
                    </div>
                  ) : (
                    <>
                      <p className="text-sm whitespace-pre-wrap wrap-break-words">
                        {msg.content}
                      </p>
                      <div className="text-[10px] mt-1 opacity-70 text-right">
                        {msg.edited ? 'edited · ' : ''}
                        {formatTime(msg.timestamp)}
                      </div>

                      {msg.username === username &&
                        msg.content !== 'This message was deleted' && (
                          <div className="flex gap-2 mt-1 text-[10px]">
                            <button onClick={() => startEdit(msg)}>Edit</button>
                            <button
                              onClick={() => deleteMessage(String(msg.id))}
                            >
                              Delete
                            </button>
                          </div>
                        )}
                    </>
                  )}
                </div>
              </div>
            )
          })}

          <div ref={messagesEndRef} />
        </div>
      </main>{' '}
      <div className="max-w-2xl mx-auto px-4 py-4">
        {typingUsers.length > 0 && (
          <div className="text-xs text-slate-400 mb-2 px-1 animate-pulse">
            {typingUsers.length === 1
              ? `${typingUsers[0]} is typing...`
              : `${typingUsers.join(', ')} as typing...`}
          </div>
        )}
      </div>
      {/* Footer input */}
      <footer className="sticky bottom-0 border-t border-slate-800 bg-slate-950/95 backdrop-blur">
        <div className="max-w-3xl mx-auto px-4 py-3">
          {typingUsers.length > 0 && (
            <div className="text-xs text-slate-400 mb-2 animate-pulse">
              {typingUsers.length === 1
                ? `${typingUsers[0]} is typing...`
                : `${typingUsers.join(', ')} are typing...`}
            </div>
          )}

          <div className="flex gap-2">
            <input
              value={input}
              onChange={(e) => {
                setInput(e.target.value)
                handleTyping()
              }}
              onKeyDown={(e) => e.key === 'Enter' && sendMessage()}
              placeholder="Type a message..."
              className="flex-1 px-4 py-3 rounded-xl bg-slate-900 border border-slate-700 text-white placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/30"
            />
            <button
              onClick={sendMessage}
              disabled={!input.trim() || connectionStatus !== 'connected'}
              className="px-5 py-3 rounded-xl bg-emerald-500 hover:bg-emerald-400 disabled:bg-slate-800 disabled:text-slate-500 text-slate-950 font-semibold"
            >
              Send
            </button>
          </div>
        </div>
      </footer>{' '}
    </div>
  )
}
