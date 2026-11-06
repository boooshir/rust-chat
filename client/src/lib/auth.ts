export async function fetchUser() {
  const protocol = window.location.protocol === 'https' ? 'https' : 'http'
  const res = await fetch(
    `${protocol}://${import.meta.env.VITE_API_URL}/api/me`,
    {
      credentials: 'include',
    },
  )
  if (!res.ok) throw new Error('Unauthorized')
  return res.json()
}

export async function isLoggedIn() {
  const protocol = window.location.protocol === 'https' ? 'https' : 'http'
  const res = await fetch(
    `${protocol}://${import.meta.env.VITE_API_URL}/api/me`,
    {
      credentials: 'include',
    },
  )
  if (!res.ok) {
    return { ok: false }
  } else {
    return { ok: true, redirectTo: '/rooms' }
  }
}
