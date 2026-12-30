/* C code of the program itself. It calls back into Rust with the square of each number. */
void check_squares(int count, void (*tell)(int square, void *with), void *with)
{
	for (int i = 0; i < count; i++)
		tell(i * i, with);
}
