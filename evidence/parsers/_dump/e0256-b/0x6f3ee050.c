
void FUN_6f3ee050(void)

{
  int *in_ECX;
  
  FUN_6f3ee110();
  if ((*(byte *)(in_ECX + 8) & 0x80) != 0) {
    in_ECX[8] = in_ECX[8] & 0xffffff7f;
    (**(code **)(*in_ECX + 0xc0))(1);
  }
  return;
}

