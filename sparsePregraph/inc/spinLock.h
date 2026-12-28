#ifndef SOAPDENOVO_SPINLOCK_H
#define SOAPDENOVO_SPINLOCK_H

#include <pthread.h>

typedef pthread_mutex_t pthread_spinlock_t;

#define pthread_spin_init(lock, pshared) pthread_mutex_init((lock), NULL)
#define pthread_spin_lock(lock) pthread_mutex_lock((lock))
#define pthread_spin_unlock(lock) pthread_mutex_unlock((lock))
#define pthread_spin_destroy(lock) pthread_mutex_destroy((lock))

#endif
