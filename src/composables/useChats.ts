import type { SpeechError } from '@/lib/speech'

import { isTauri } from '@tauri-apps/api/core'
import { computed, ref } from 'vue'

import { useTimeoutFn } from '@vueuse/core'
import { useI18n } from 'vue-i18n'

import { errorCode, speech } from '@/lib/speech'

export interface Message {
    time: string
    text: string
}

export interface Chat {
    id: number
    title: string
    draft: string
    messages: Message[]
}

function createSampleChats(): Chat[] {
    return [
        {
            id: 1,
            title: 'Вечер с друзьями',
            draft: 'Привет, Андрей',
            messages: [
                { time: '21:39', text: 'Всем привет!' },
                { time: '21:41', text: 'Как меня слышно?' },
                { time: '21:44', text: 'Отлично, я уже в игре.' },
                { time: '21:48', text: 'Начинайте, я с вами.' },
            ],
        },
        {
            id: 2,
            title: 'Рабочий созвон',
            draft: '',
            messages: [
                { time: '16:15', text: 'Коллеги, добрый день!' },
                { time: '16:20', text: 'Сейчас покажу экран.' },
            ],
        },
        {
            id: 3,
            title: 'Кооператив',
            draft: '',
            messages: [
                { time: '14:02', text: 'Я в лобби.' },
                { time: '14:05', text: 'Кидайте приглашение.' },
            ],
        },
        {
            id: 4,
            title: 'Проверка звука',
            draft: '',
            messages: [
                { time: '12:10', text: 'Раз, два, три. Проверка звука.' },
            ],
        },
    ]
}

export function useChats() {
    const { locale } = useI18n()
    const native = isTauri()
    const chats = ref<Chat[]>(native ? [{
        id: 1,
        title: '',
        draft: '',
        messages: []
    }] : createSampleChats())
    const error = ref<SpeechError>()
    const current = ref(chats.value[0])
    const queue = ref<Message[]>([])
    const preview = ref(current.value.messages.at(-1))
    const playing = computed(() => queue.value[0] ?? preview.value)

    const { start, stop } = useTimeoutFn(() => {
        preview.value = undefined
        queue.value.shift()
        if (queue.value.length) start()
    }, 2500, { immediate: !native })

    function play(message: Message) {
        if (queue.value.includes(message)) return
        preview.value = undefined
        error.value = undefined
        queue.value.push(message)
        if (!native) {
            if (queue.value.length === 1) start()
            return
        }

        const active = queue.value
        function finish(code: SpeechError | null) {
            if (queue.value !== active) return
            const index = active.indexOf(message)
            if (index >= 0) active.splice(index, 1)
            if (code) error.value = code
        }
        speech.say(message.text, finish).catch(reason => finish(errorCode(reason)))
    }

    function stopPlayback() {
        stop()
        if (native) speech.stop().catch(reason => error.value = errorCode(reason))
        preview.value = undefined
        queue.value = []
    }

    function newChat() {
        if (!current.value.messages.length && !current.value.draft) return
        chats.value.unshift({
            id: chats.value.length + 1,
            title: '',
            draft: '',
            messages: []
        })
        current.value = chats.value[0]
    }

    function send() {
        const chat = current.value
        const text = chat.draft.trim()
        if (!text) return

        const time = new Date().toLocaleTimeString(locale.value, { hour: '2-digit', minute: '2-digit' })
        const message = { text, time }
        chat.messages.push(message)
        chat.draft = ''
        if (!chat.title) chat.title = text.split('\n')[0]
        if (chats.value[0] !== chat) {
            chats.value.splice(chats.value.indexOf(chat), 1)
            chats.value.unshift(chat)
        }
        play(message)
    }

    return {
        chats,
        current,
        newChat,
        send,
        queue,
        playing,
        play,
        stopPlayback,
        error
    }
}
