
uint FUN_6f399290(uint param_1)

{
  int *piVar1;
  uint *puVar2;
  uint uVar3;
  int in_ECX;
  
  uVar3 = FUN_6f17a710();
  if (*(uint *)(in_ECX + 0x1ac) != 0xffffffff) {
    piVar1 = (int *)(*(int *)(in_ECX + 0x1a4) + (*(uint *)(in_ECX + 0x1ac) & uVar3) * 0xc);
    for (puVar2 = (uint *)piVar1[2]; 0 < (int)puVar2; puVar2 = *(uint **)(*piVar1 + 4 + (int)puVar2)
        ) {
      if ((*puVar2 == uVar3) && (puVar2[5] == param_1)) {
        return puVar2[6];
      }
    }
  }
  return 0;
}

