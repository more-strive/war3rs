
void FUN_6f5306d0(void)

{
  int iVar1;
  int iVar2;
  int in_ECX;
  
  iVar1 = *(int *)(in_ECX + 0x30);
  if (iVar1 == 0) {
    iVar1 = FUN_6f038ae0();
  }
  FUN_6f668890();
  iVar2 = FUN_6f23db10(*(undefined4 *)(in_ECX + 0x124),0,0,0);
  if (0 < iVar2) {
    iVar1 = FUN_6f1ccf10(iVar1);
    if (iVar1 != 0) {
      FUN_6f3d8ae0(0,0);
    }
  }
  return;
}

