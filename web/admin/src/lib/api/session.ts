// Logging in and out, and who is logged in.

import { request } from './client.ts';

export interface Me {
	id: string;
	username: string;
	/** A moderator reads the Map and the official server, and deals with the players. */
	role: 'admin' | 'moderator';
	/** The skin of their profile on the network, for their head; `null` for none chosen. */
	skin?: string | null;
}

export const sessionApi = {
	login: (username: string, password: string) =>
		request<{ username: string }>('POST', '/session', { username, password }),
	logout: () => request<void>('DELETE', '/session'),
	me: () => request<Me>('GET', '/me')
};
