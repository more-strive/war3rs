
void FUN_6f3e9c70(void)

{
  int *in_ECX;
  
  FUN_6f3e9d30();
  if (in_ECX[0x24] != 0) {
    (**(code **)(*in_ECX + 0xbc))(1);
    in_ECX[8] = in_ECX[8] | 0x80;
  }
  return;
}

