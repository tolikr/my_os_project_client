#![no_std]
#![no_main]

use core::panic::PanicInfo;

// Помещаем точку входа в специальную секцию, которую линкер поставит на адрес 0x1000
#[unsafe(no_mangle)]
#[link_section = ".text._start"]
pub extern "C" fn _start() -> ! {
    // Приветственное сообщение посимвольно (простейший аналог print)
    print_str("Hello from User Space!\n");

    // Вызываем сисколл завершения работы (Exit)
    syscall_exit(0);
}

/// Функция отправки системного вызова печати символа
fn syscall_putchar(ch: u8) {
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") 1,       // Номер сисколла (1 = PUTCHAR)
            in("a0") ch as usize, // Аргумент (символ)
        );
    }
}

/// Функция завершения процесса
fn syscall_exit(code: usize) -> ! {
    unsafe {
        core::arch::asm!(
            "ecall",
            in("a7") 2,       // Номер сисколла (2 = EXIT)
            in("a0") code,    // Код возврата
            options(noreturn)
        );
    }
}

/// Небольшой хелпер для печати строк
fn print_str(s: &str) {
    for byte in s.bytes() {
        syscall_putchar(byte);
    }
}

// Обязательный обработчик паники для no_std
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // В случае паники просто жестко завершаем процесс с ошибкой 99
    syscall_exit(99);
}