import type { PaddleCheckout } from '@/types';

/* Paddle.js, loaded from Paddle's own address only by the pages that open a checkout: the order's page and `/pay`.
   The page gives it a transaction's id and nothing else; the item and the amount are the server's. */

interface PaddleEvent {
    name?: string;
}

interface PaddleJs {
    Environment: { set(environment: string): void };
    Initialize(options: { token: string; eventCallback?: (event: PaddleEvent) => void }): void;
    Checkout: {
        open(options: { transactionId: string; customer?: { email: string }; settings?: Record<string, string> }): void;
    };
}

declare global {
    interface Window {
        Paddle?: PaddleJs;
    }
}

const SOURCE = 'https://cdn.paddle.com/paddle/v2/paddle.js';
let loading: Promise<PaddleJs> | null = null;
let listener: (event: PaddleEvent) => void = () => {};

function load(): Promise<PaddleJs> {
    loading ??= new Promise((resolve, reject) => {
        const script = document.createElement('script');
        script.src = SOURCE;
        script.onload = () => (window.Paddle ? resolve(window.Paddle) : reject(new Error('Paddle.js did not load')));
        script.onerror = () => {
            loading = null;
            reject(new Error('Paddle.js did not load'));
        };
        document.head.appendChild(script);
    });

    return loading;
}

let ready: Promise<PaddleJs> | null = null;

/** Paddle.js initialised once for this account's environment. With `_ptxn` in the address, it opens that
 * transaction's checkout by itself. `onEvent` hears its events, which are hints and never proof of payment. */
export function paddle(checkout: PaddleCheckout, onEvent: (name: string) => void = () => {}): Promise<PaddleJs> {
    listener = (event) => onEvent(event.name ?? '');
    ready ??= load().then((js) => {
        if (checkout.environment === 'sandbox') js.Environment.set('sandbox');
        js.Initialize({ token: checkout.client_token, eventCallback: (event) => listener(event) });

        return js;
    });

    return ready;
}
