import { createRouter, createWebHashHistory } from 'vue-router'

import HomeView from '@/pages/HomeView.vue'

export default createRouter({
    history: createWebHashHistory(),
    routes: [
        { path: '/', component: HomeView },
    ],
})
