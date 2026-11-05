export async function fetchUser() {
  const res = await fetch(`http://${import.meta.env.VITE_API_URL}/api/me`, {
    credentials: 'include',
  })
  if (!res.ok) throw new Error('Unauthorized')
  return res.json()
}
