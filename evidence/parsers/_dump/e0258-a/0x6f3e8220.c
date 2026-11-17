
char FUN_6f3e8220(int param_1)

{
  char cVar1;
  int iVar2;
  int iVar3;
  int *in_ECX;
  
  if (param_1 == 0xd0003) {
    return -0x23;
  }
  iVar2 = (**(code **)(*in_ECX + 0x308))();
  iVar3 = (**(code **)(*in_ECX + 0x30c))();
  if (iVar2 != 0) {
    return (iVar3 != 0) + ',';
  }
  cVar1 = -0x23;
  if (iVar3 != 0) {
    cVar1 = 'c';
  }
  return cVar1;
}

