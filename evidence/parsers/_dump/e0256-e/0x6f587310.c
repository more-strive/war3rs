
void FUN_6f587310(void)

{
  int iVar1;
  int *in_ECX;
  int iVar2;
  
  iVar2 = 7;
  do {
    iVar2 = iVar2 + -1;
    iVar1 = (**(code **)(*in_ECX + 0x32c))(iVar2);
    if (iVar1 != 0) {
      (**(code **)(*in_ECX + 0x330))(iVar2,0,0);
    }
  } while (iVar2 != 0);
  return;
}

